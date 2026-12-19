use std::fs::{create_dir_all, metadata, write, File};
use std::time::Duration;
use tempfile::tempdir;
use super::{DirCache, Instant, Path, PathFilter, STALE_AFTER};
impl DirCache {
    pub(crate) fn expire(&self, dir: &Path) {
        self.inner.lock().unwrap().get_mut(dir).unwrap().last_checked = Instant::now()
            - STALE_AFTER;
    }
}
#[test]
fn expired_listing_refreshes_file_metadata_without_directory_change() {
    let root = tempdir().unwrap();
    let path = root.path().join("file");
    write(&path, "old").unwrap();
    let original = metadata(&path).unwrap().modified().unwrap();
    let parent = metadata(root.path()).unwrap().modified().unwrap();
    let cache = DirCache::new(4);
    let previous = cache.list(root.path()).unwrap().files[0].clone();
    write(&path, "new").unwrap();
    File::open(&path).unwrap().set_modified(original + Duration::from_secs(2)).unwrap();
    assert_eq!(metadata(root.path()).unwrap().modified().unwrap(), parent);
    cache.expire(root.path());
    let current = &cache.list(root.path()).unwrap().files[0];
    assert_eq!(current.size, previous.size);
    assert_ne!(current.mtime_ns, previous.mtime_ns);
}
#[test]
fn include_pattern_keeps_directories_containing_matching_files() {
    let root = tempdir().unwrap();
    create_dir_all(root.path().join("a/b")).unwrap();
    create_dir_all(root.path().join("skip")).unwrap();
    write(root.path().join("top.md"), "x").unwrap();
    write(root.path().join("a/b/deep.md"), "x").unwrap();
    let include = ["**/*.md".to_string()];
    let exclude = ["skip".to_string()];
    let filter = PathFilter::new(&include, &exclude).unwrap();
    let cache = DirCache::new(8);
    let listing = cache.list_with_filter(root.path(), root.path(), &filter).unwrap();
    assert_eq!(listing.dirs, ["a"]);
    let nested = cache
        .list_with_filter(&root.path().join("a"), root.path(), &filter)
        .unwrap();
    assert_eq!(nested.dirs, ["b"]);
    let deep = cache
        .list_with_filter(&root.path().join("a/b"), root.path(), &filter)
        .unwrap();
    assert_eq!(deep.files.len(), 1);
}
