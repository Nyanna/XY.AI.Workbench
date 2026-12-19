mod snapshot_artifact;
pub(super) use snapshot_artifact::SnapshotArtifact;
use std::fs::{create_dir, remove_dir_all};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::env::temp_dir;
use std::io::ErrorKind::AlreadyExists;
pub(super) struct Scratch(pub(super) PathBuf);
impl Scratch {
    pub(super) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let nonce = NEXT.fetch_add(1, Relaxed);
            let path = temp_dir()
                .join(format!("resident-file-test-{}-{nonce}", std::process::id()));
            match create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == AlreadyExists => continue,
                Err(error) => panic!("{}: {error}", path.display()),
            }
        }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
