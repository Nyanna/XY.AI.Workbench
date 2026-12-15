use std::env::temp_dir;
use std::fs::write;
use std::path::PathBuf;

pub(crate) fn temp_fileEntry(name: &str, bytes: &[u8]) -> PathBuf {
    let path = temp_dir()
        .join(format!("entry_store_{}_{}", std::process::id(), name));
    write(&path, bytes).unwrap();
    path
}
