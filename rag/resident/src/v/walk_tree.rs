use crate::t::resident_error::ResidentError;
use crate::t::tree_filter::TreeFilter;
use crate::v::source_file::SourceFile;
use std::collections::HashSet;
use std::io::{self, Read};
use std::path::{self, Path, PathBuf};
const BINARY_PROBE_BYTES: usize = 8 * 1024;
pub(crate) fn walk_tree(
    root: &Path,
    filter: &TreeFilter,
) -> Result<Vec<SourceFile>, ResidentError> {
    let mut files = Vec::new();
    visit_tree(
        root,
        filter,
        |file, _| {
            files.push(file);
            Ok(())
        },
    )?;
    Ok(files)
}
/// Visits readable text files and returns the number of skipped file candidates.
pub(crate) fn visit_tree(
    root: &Path,
    filter: &TreeFilter,
    mut visit: impl FnMut(SourceFile, String) -> Result<(), ResidentError>,
) -> Result<usize, ResidentError> {
    let root_error = |source| ResidentError::Io {
        path: root.to_path_buf(),
        source,
    };
    let absolute = path::absolute(root).map_err(root_error)?;
    let meta = fs::symlink_metadata(&absolute).map_err(root_error)?;
    if !(meta.is_dir() || (meta.is_symlink() && filter.follow_symlinks)) {
        return Err(
            root_error(
                io::Error::new(io::ErrorKind::InvalidInput, "expected a directory"),
            ),
        );
    }
    let dirs = fs::read_dir(&absolute).map_err(root_error)?;
    let mut visited = HashSet::new();
    if filter.follow_symlinks {
        visited.insert(fs::canonicalize(&absolute).map_err(root_error)?);
    }
    let mut walker = TreeWalker {
        filter,
        visited,
        skipped: 0,
        visit: &mut visit,
    };
    walker.directory(dirs, Path::new(""), Some(root))?;
    Ok(walker.skipped)
}
struct TreeWalker<'a, F> {
    filter: &'a TreeFilter,
    visited: HashSet<PathBuf>,
    skipped: usize,
    visit: &'a mut F,
}
impl<F: FnMut(SourceFile, String) -> Result<(), ResidentError>> TreeWalker<'_, F> {
    fn directory(
        &mut self,
        entries: ReadDir,
        rel: &Path,
        root: Option<&Path>,
    ) -> Result<(), ResidentError> {
        let mut children = Vec::new();
        for entry in entries {
            match entry {
                Ok(entry) => children.push(entry),
                Err(source) => {
                    match root {
                        Some(path) => {
                            return Err(ResidentError::Io {
                                path: path.to_path_buf(),
                                source,
                            });
                        }
                        None => self.skipped += 1,
                    }
                }
            }
        }
        children.sort_unstable_by_key(|entry| entry.file_name());
        for entry in children {
            let name = entry.file_name();
            let abs = entry.path();
            let rel = rel.join(&name);
            let Ok(kind) = entry.file_type() else {
                self.skipped += 1;
                continue;
            };
            let (is_dir, is_file) = if kind.is_symlink() {
                if !self.filter.follow_symlinks {
                    continue;
                }
                let Ok(meta) = fs::metadata(&abs) else {
                    self.skipped += 1;
                    continue;
                };
                (meta.is_dir(), meta.is_file())
            } else {
                (kind.is_dir(), kind.is_file())
            };
            if is_dir {
                if name.as_encoded_bytes().starts_with(b".")
                    || self.filter.skip_dirs.iter().any(|skip| name == skip.as_str())
                {
                    continue;
                }
                if self.filter.follow_symlinks {
                    match fs::canonicalize(&abs) {
                        Ok(canonical) if !self.visited.insert(canonical.clone()) => {
                            continue;
                        }
                        Ok(_) => {}
                        Err(_) => {
                            self.skipped += 1;
                            continue;
                        }
                    }
                }
                match fs::read_dir(&abs) {
                    Ok(entries) => self.directory(entries, &rel, None)?,
                    Err(_) => self.skipped += 1,
                }
            } else if is_file {
                if let Some((source, text)) = read_source(abs, &rel, self.filter) {
                    (self.visit)(source, text)?;
                } else {
                    self.skipped += 1;
                }
            } else {
                self.skipped += 1;
            }
        }
        Ok(())
    }
}
fn read_source(
    abs_path: PathBuf,
    rel: &Path,
    filter: &TreeFilter,
) -> Option<(SourceFile, String)> {
    if !filter.extensions.is_empty() {
        let ext = rel.extension()?.to_str()?;
        if !filter.extensions.iter().any(|allowed| ext.eq_ignore_ascii_case(allowed)) {
            return None;
        }
    }
    let rel_path = rel
        .components()
        .map(|part| part.as_os_str().to_str())
        .collect::<Option<Vec<_>>>()?
        .join("/");
    let file = File::open(&abs_path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > filter.max_file_bytes {
        return None;
    }
    let mut reader = file.take(filter.max_file_bytes.saturating_add(1));
    let mut bytes = Vec::new();
    Read::by_ref(&mut reader)
        .take(BINARY_PROBE_BYTES as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.contains(&0) {
        return None;
    }
    reader.read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > filter.max_file_bytes || bytes.len() as u64 != meta.len() {
        return None;
    }
    let text = String::from_utf8(bytes).ok()?;
    let (mtime_secs, mtime_nanos) = file_mtime(&meta)?;
    let source = SourceFile {
        rel_path,
        abs_path,
        len: meta.len(),
        mtime_secs,
        mtime_nanos,
    };
    Some((source, text))
}
#[cfg(test)]
#[path = "test/walk_tree.rs"]
mod tests;
use crate::v::file_mtime::file_mtime;
use std::fs::{self, File, ReadDir};
