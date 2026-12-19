use std::fs::{
    create_dir_all, read_to_string, remove_dir, remove_file as unlink, rename,
    symlink_metadata, File, Metadata, OpenOptions,
};
use std::io::{Error, ErrorKind, Read, Result as IoResult, Write};
use std::path::{Path, PathBuf};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{from_value, to_value};
use std::iter::once;
use self::Prepared::{NoText as NoIndex, Ready};
use self::State::{Indexed, NoText, Pending};
use crate::core::persistence::LayerStorage;
use crate::layers::corpus_files::{
    confirmed_removed, visible_relative, FileEntry, MAX_FILE_SIZE,
};
use crate::layers::dir_cache::modified_ns;
use crate::layers::trigram::normalize::normalize_bytes;
use super::backend::Submitted::{Enqueued, Finished};
use super::backend::{Backend, Delta, NORMALIZER_ID};
use self::Started::{Settled, Waiting};
const RECORD_PREFIX: &str = "idx:";
const TEXT_NAME: &str = ".text";
const INDEX_NAME: &str = ".index.parquet";
pub(super) struct Mirror<'a> {
    storage: &'a LayerStorage,
    directory: PathBuf,
    document_root: &'a Path,
    _lock: File,
}
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
struct Stamp {
    mtime_ns: u64,
    size: u64,
}
impl Stamp {
    fn of(meta: &Metadata) -> Self {
        Self {
            mtime_ns: modified_ns(meta),
            size: meta.len(),
        }
    }
    fn read(path: &Path) -> IoResult<Self> {
        let meta = symlink_metadata(path)?;
        if !meta.is_file() || meta.modified().is_err() {
            return Err(Error::other("not a regular file with a modification time"));
        }
        Ok(Self::of(&meta))
    }
}
#[derive(Deserialize, Serialize)]
struct Record {
    document_root: PathBuf,
    source: Stamp,
    normalizer: String,
    state: State,
}
#[derive(Deserialize, Serialize)]
enum State {
    Pending,
    NoText { mirror: Stamp },
    Indexed { mirror: Stamp, parquet: Stamp },
}
pub(super) enum Prepared<T> {
    NoText,
    Ready { index: T, refreshed: bool },
}
pub(super) enum Started<I, P> {
    Settled(Prepared<I>),
    Waiting(P, Ticket),
}
/// What `Mirror::finish` needs to record a publication that was started earlier.
pub(super) struct Ticket {
    key: String,
    record: Record,
    mirror: Stamp,
    index_path: PathBuf,
}
impl<'a> Mirror<'a> {
    pub(super) fn lock(
        storage: &'a LayerStorage,
        document_root: &'a Path,
    ) -> Result<Self> {
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(storage.path_for(".update.lock")?)?;
        lock.lock()?;
        Ok(Self {
            storage,
            directory: storage.path_for("mirror")?,
            document_root,
            _lock: lock,
        })
    }
    pub(super) fn directory(&self) -> &Path {
        &self.directory
    }
    /// Brings the mirror up to date and enqueues the index publication.
    /// Files whose index is already current finish immediately.
    pub(super) fn start<B: Backend>(
        &self,
        file: &FileEntry,
        backend: &B,
    ) -> Result<Started<B::Index, B::Pending>> {
        let rel = Path::new(&file.rel);
        ensure!(
            ! rel.as_os_str().is_empty() && visible_relative(rel), "invalid mirror path"
        );
        let key = format!("{RECORD_PREFIX}{}", file.rel);
        let directory = self.directory.join(rel);
        let text_path = directory.join(TEXT_NAME);
        let index_path = directory.join(INDEX_NAME);
        let cached_source = Stamp {
            mtime_ns: file.mtime_ns,
            size: file.size,
        };
        let previous = self
            .record(&key)?
            .filter(|record| {
                record.document_root.as_path() == self.document_root
                    && record.normalizer == NORMALIZER_ID
            });
        let mut baseline = None;
        if let Some(record) = previous {
            let current = record.source == cached_source;
            match record.state {
                Indexed {
                    mirror,
                    parquet,
                } if same_stamp(&text_path, mirror) && same_stamp(&index_path, parquet)
                    && parquet.mtime_ns >= mirror.mtime_ns => {
                    if current {
                        if let Ok(index) = backend.open(&index_path) {
                            return Ok(Settled(Ready { index, refreshed: false }));
                        }
                    } else {
                        baseline = read_to_string(&text_path).ok();
                    }
                }
                NoText { mirror } if current && same_stamp(&text_path, mirror) => {
                    return Ok(Settled(NoIndex));
                }
                _ => {}
            }
        }
        let (bytes, source) = read_source(&file.abs)?;
        let normalized = normalize_bytes(&bytes).unwrap_or_default();
        let delta = baseline.as_deref().map(|old| line_delta(old, &normalized));
        let record = Record {
            document_root: self.document_root.to_owned(),
            source,
            normalizer: NORMALIZER_ID.to_owned(),
            state: Pending,
        };
        self.storage.put(&key, &to_value(&record)?)?;
        create_dir_all(&directory)?;
        write_mirror(&text_path, &normalized)?;
        let mirror = Stamp::read(&text_path)?;
        let ticket = Ticket {
            key,
            record,
            mirror,
            index_path,
        };
        if normalized.trim().is_empty() {
            return self.finish(ticket, false, backend).map(Settled);
        }
        match backend.submit(&text_path, &ticket.index_path, delta.as_ref())? {
            Finished(published) => self.finish(ticket, published, backend).map(Settled),
            Enqueued(pending) => Ok(Waiting(pending, ticket)),
        }
    }
    /// Records the outcome of a publication started with `start`.
    pub(super) fn finish<B: Backend>(
        &self,
        mut ticket: Ticket,
        published: bool,
        backend: &B,
    ) -> Result<Prepared<B::Index>> {
        let prepared = if published {
            let parquet = Stamp::read(&ticket.index_path)?;
            ensure!(
                parquet.mtime_ns >= ticket.mirror.mtime_ns,
                "published Parquet is older than its mirror"
            );
            let index = backend
                .open(&ticket.index_path)
                .context("reopening published Parquet")?;
            ticket.record.state = Indexed {
                mirror: ticket.mirror,
                parquet,
            };
            Ready { index, refreshed: true }
        } else {
            remove_file(&ticket.index_path)?;
            ticket.record.state = NoText { mirror: ticket.mirror };
            NoIndex
        };
        self.storage.put(&ticket.key, &to_value(ticket.record)?)?;
        Ok(prepared)
    }
    pub(super) fn prune(&self, prefix: &Path) -> Result<()> {
        let mut first_error = None;
        for key in self.storage.keys(RECORD_PREFIX)? {
            let Some(name) = key.strip_prefix(RECORD_PREFIX) else { continue };
            let rel = Path::new(name);
            if !rel.starts_with(prefix) || rel.as_os_str().is_empty()
                || !visible_relative(rel)
            {
                continue;
            }
            let prune = || -> Result<()> {
                if self
                    .record(&key)?
                    .is_none_or(|record| {
                        record.document_root.as_path() != self.document_root
                    }) || !confirmed_removed(&self.document_root.join(rel))
                {
                    return Ok(());
                }
                let directory = self.directory.join(rel);
                for name in [INDEX_NAME, TEXT_NAME, ".index.parquet.tmp", ".text.tmp"] {
                    remove_file(&directory.join(name))?;
                }
                self.storage.delete(&key)?;
                let mut parent = directory.as_path();
                while parent != self.directory && remove_dir(parent).is_ok() {
                    parent = parent.parent().expect("mirror directory has a parent");
                }
                Ok(())
            };
            if let Err(error) = prune() {
                first_error
                    .get_or_insert_with(|| error.context(format!("pruning {name}")));
            }
        }
        first_error.map_or(Ok(()), Err)
    }
    fn record(&self, key: &str) -> Result<Option<Record>> {
        Ok(self.storage.get(key)?.and_then(|value| from_value(value).ok()))
    }
}
fn same_stamp(path: &Path, stamp: Stamp) -> bool {
    Stamp::read(path).is_ok_and(|current| current == stamp)
}
fn remove_file(path: &Path) -> IoResult<()> {
    match unlink(path) {
        Err(
            error,
        ) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Ok(())
        }
        result => result,
    }
}
fn write_mirror(path: &Path, text: &str) -> IoResult<()> {
    let tmp = path.with_file_name(".text.tmp");
    let result = (|| {
        remove_file(&tmp)?;
        let mut file = File::create_new(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = remove_file(&tmp);
    }
    result
}
fn read_source(path: &Path) -> Result<(Vec<u8>, Stamp)> {
    ensure!(
        path.canonicalize() ?.as_path() == path && symlink_metadata(path) ?.is_file(),
        "not a regular source at the selected corpus path"
    );
    let file = File::open(path)?;
    let meta = file.metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= MAX_FILE_SIZE,
        "source is not a regular file within the size limit"
    );
    let stamp = Stamp::of(&meta);
    let mut bytes = Vec::new();
    (&file).take(MAX_FILE_SIZE + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 == stamp.size && Stamp::of(& file.metadata() ?) == stamp,
        "source changed during read"
    );
    Ok((bytes, stamp))
}
pub(super) fn read_normalized(directory: &Path, relative: &str) -> IoResult<String> {
    read_to_string(directory.join(relative).join(TEXT_NAME))
}
pub(super) fn read_original(path: &Path) -> Result<String> {
    let (bytes, _) = read_source(path)?;
    ensure!(! bytes.contains(& 0), "original contains a NUL byte");
    Ok(String::from_utf8(bytes)?)
}
fn line_delta(old: &str, new: &str) -> Delta {
    let old: Vec<_> = old.split_inclusive('\n').collect();
    let new: Vec<_> = new.split_inclusive('\n').collect();
    let mut delta = Delta::default();
    if old.len() != new.len() {
        let start = old.iter().zip(&new).take_while(|(a, b)| a == b).count() + 1;
        if start <= old.len() {
            delta.remove.push(start..old.len() + 1);
        }
        if start <= new.len() {
            delta.add.push(start..new.len() + 1);
        }
    } else {
        let mut start = None;
        for (i, differs) in old
            .iter()
            .zip(&new)
            .map(|(a, b)| a != b)
            .chain(once(false))
            .enumerate()
        {
            if differs {
                start.get_or_insert(i + 1);
            } else if let Some(start) = start.take() {
                delta.remove.push(start..i + 1);
                delta.add.push(start..i + 1);
            }
        }
    }
    delta
}
#[cfg(test)]
#[path = "test/mirror.rs"]
mod tests;
