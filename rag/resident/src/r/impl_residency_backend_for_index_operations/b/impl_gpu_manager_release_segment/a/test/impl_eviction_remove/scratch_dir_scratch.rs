use std::env::temp_dir;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;
use std::path::PathBuf;

pub(crate) fn scratch_dirScratch(tag: &str) -> PathBuf {
    let dir = temp_dir()
        .join(format!("embedding_output_{tag}_{}", std::process::id()));
    let _ = remove_dir_all(&dir);
    create_dir_all(&dir).unwrap();
    dir
}
