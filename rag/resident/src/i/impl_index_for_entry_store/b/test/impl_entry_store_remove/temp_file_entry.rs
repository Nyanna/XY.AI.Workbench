use std::path::PathBuf;

pub(crate) fn temp_fileEntry(name: &str, bytes: &[u8]) -> PathBuf {
    let path = std::env::temp_dir()
        .join(format!("entry_store_{}_{}", std::process::id(), name));
    std::fs::write(&path, bytes).unwrap();
    path
}
