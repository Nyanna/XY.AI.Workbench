use std::path::PathBuf;

pub(crate) fn temp_fileIndex(name: &str) -> PathBuf {
    let path = std::env::temp_dir()
        .join(format!("index_open_{}_{}", std::process::id(), name));
    std::fs::write(&path, b"dummy-bytes").unwrap();
    path
}
