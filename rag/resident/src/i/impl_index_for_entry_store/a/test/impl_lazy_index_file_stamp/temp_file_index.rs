use std::env::temp_dir;
use std::fs::write;
use std::path::PathBuf;

pub(crate) fn temp_fileIndex(name: &str) -> PathBuf {
    let path = temp_dir()
        .join(format!("index_open_{}_{}", std::process::id(), name));
    write(&path, b"dummy-bytes").unwrap();
    path
}
