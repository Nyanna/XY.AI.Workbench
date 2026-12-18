use std::fs::symlink_metadata;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use rayon::prelude::*;
use crate::layers::dir_cache::DirCache;
pub(crate) const MAX_FILE_SIZE: u64 = 5 * 1024 * 1024;
pub(crate) struct FileEntry {
    pub(crate) rel: String,
    pub(crate) abs: PathBuf,
    pub(crate) mtime_ns: u64,
    pub(crate) size: u64,
}
fn join_rel(prefix: &str, name: &str) -> String {
    if prefix.is_empty() { name.to_owned() } else { format!("{prefix}/{name}") }
}
pub(crate) fn collect_files(
    cache: &DirCache,
    root: &Path,
    prefix: &str,
) -> Vec<FileEntry> {
    let Ok(listing) = cache.list_revalidated(root) else { return Vec::new() };
    let mut files: Vec<_> = listing
        .files
        .iter()
        .map(|file| FileEntry {
            rel: join_rel(prefix, &file.name),
            abs: root.join(&file.name),
            mtime_ns: file.mtime_ns,
            size: file.size,
        })
        .collect();
    let nested: Vec<_> = listing
        .dirs
        .par_iter()
        .map(|name| { collect_files(cache, &root.join(name), &join_rel(prefix, name)) })
        .collect();
    files.extend(nested.into_iter().flatten());
    files
}
pub(crate) fn visible_relative(path: &Path) -> bool {
    path.components()
        .all(|part| {
            matches!(
                part, Component::Normal(name) if name.to_str().is_some_and(| name | !
                name.starts_with('.'))
            )
        })
}
pub(crate) fn confirmed_removed(path: &Path) -> bool {
    match symlink_metadata(path) {
        Ok(meta) => !meta.is_file(),
        Err(error) => {
            matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
        }
    }
}
