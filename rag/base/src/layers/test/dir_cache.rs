use std::fs::{metadata, write, File};
use std::time::Duration;

use tempfile::tempdir;

use super::{DirCache, Instant, Path, STALE_AFTER};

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
