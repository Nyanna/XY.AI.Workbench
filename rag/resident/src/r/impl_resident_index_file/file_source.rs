use crate::a::chunk_meta::ChunkMeta;
use crate::a::file_mtime::file_mtime;
use crate::a::resident_error::ResidentError;
use std::fs::{canonicalize, metadata, File};
use std::io::Read;
use std::ops::Range;
use std::path::Path;
use std::path::Component::Normal;
use crate::a::resident_error::ResidentError::{Config, Index, Io, Task};
pub(super) struct FileSource {
    root: String,
    path: String,
    pub(super) text: String,
    len: usize,
    mtime: (i64, u32),
}
impl FileSource {
    pub(super) fn read(
        document_root: &Path,
        relative_path: &Path,
        max_bytes: u64,
    ) -> Result<Option<Self>, ResidentError> {
        let invalid_path = || Config(
            format!(
                "expected a nonempty UTF-8 path relative to the document root: {}",
                relative_path.display(),
            ),
        );
        let mut parts = Vec::new();
        for part in relative_path.components() {
            let Normal(name) = part else {
                return Err(invalid_path());
            };
            parts.push(name.to_str().ok_or_else(invalid_path)?);
        }
        if parts.is_empty() {
            return Err(invalid_path());
        }
        let root = canonicalize(document_root)
            .map_err(|source| Io {
                path: document_root.to_path_buf(),
                source,
            })?;
        let path = root.join(relative_path);
        let io = |source| Io { path: path.clone(), source };
        let resolved = canonicalize(&path).map_err(io)?;
        if !resolved.starts_with(&root) {
            return Err(
                Config(
                    format!("source is outside the document root: {}", path.display()),
                ),
            );
        }
        let root_name = root
            .to_str()
            .ok_or_else(|| Config(
                format!("document root is not UTF-8: {}", root.display(),),
            ))?;
        let not_file = || Task(format!("not a regular source file: {}", path.display()));
        if !metadata(&resolved).map_err(io)?.is_file() {
            return Err(not_file());
        }
        let file = File::open(&resolved).map_err(io)?;
        let meta = file.metadata().map_err(io)?;
        if !meta.is_file() {
            return Err(not_file());
        }
        let too_large = || Task(
            format!("source exceeds {max_bytes} bytes: {}", path.display()),
        );
        if meta.len() > max_bytes {
            return Err(too_large());
        }
        let mut bytes = Vec::new();
        file.take(max_bytes.saturating_add(1)).read_to_end(&mut bytes).map_err(io)?;
        if bytes.len() as u64 > max_bytes {
            return Err(too_large());
        }
        if bytes.len() as u64 != meta.len() {
            return Err(
                Task(format!("source length changed during read: {}", path.display())),
            );
        }
        if bytes.contains(&0) {
            return Ok(None);
        }
        let Ok(text) = String::from_utf8(bytes) else {
            return Ok(None);
        };
        if text.trim().is_empty() {
            return Ok(None);
        }
        let mtime = file_mtime(&meta)
            .ok_or_else(|| Task(
                format!("cannot encode source modification time: {}", path.display(),),
            ))?;
        Ok(
            Some(Self {
                root: root_name.to_owned(),
                path: parts.join("/"),
                len: text.len(),
                text,
                mtime,
            }),
        )
    }
    pub(super) fn line_offsets(&self) -> Vec<usize> {
        line_offsets(&self.text)
    }
    /// Copy without the text; sufficient for `chunk_meta` and `matches`.
    pub(super) fn detached(&self) -> Self {
        Self {
            root: self.root.clone(),
            path: self.path.clone(),
            text: String::new(),
            len: self.len,
            mtime: self.mtime,
        }
    }
    pub(super) fn chunk_meta(
        &self,
        lines: Range<usize>,
        chunk: usize,
        offsets: &[usize],
    ) -> Result<ChunkMeta, ResidentError> {
        let bad_range = || Index(
            format!("invalid source line interval for {}", self.path),
        );
        let start = lines.start.checked_sub(1).ok_or_else(bad_range)?;
        let end = lines.end.checked_sub(1).ok_or_else(bad_range)?;
        if start >= end {
            return Err(bad_range());
        }
        let byte_start = *offsets.get(start).ok_or_else(bad_range)? as u64;
        let byte_end = *offsets.get(end).ok_or_else(bad_range)? as u64;
        Ok(ChunkMeta {
            path: self.path.clone(),
            root: self.root.clone(),
            byte_start,
            byte_end,
            line_start: u32::try_from(lines.start).map_err(|_| bad_range())?,
            line_end: u32::try_from(lines.end).map_err(|_| bad_range())?,
            chunk: u32::try_from(chunk).map_err(|_| bad_range())?,
            file_len: self.len as u64,
            mtime_secs: self.mtime.0,
            mtime_nanos: Some(self.mtime.1),
        })
    }
    pub(super) fn matches(&self, meta: &ChunkMeta) -> bool {
        meta.path == self.path && meta.root == self.root
    }
}
pub(super) fn line_offsets(text: &str) -> Vec<usize> {
    let mut offsets = vec![0];
    offsets.extend(text.match_indices('\n').map(|(byte, _)| byte + 1));
    if offsets.last() != Some(&text.len()) {
        offsets.push(text.len());
    }
    offsets
}
#[cfg(test)]
#[path = "test/file_source.rs"]
mod tests;
