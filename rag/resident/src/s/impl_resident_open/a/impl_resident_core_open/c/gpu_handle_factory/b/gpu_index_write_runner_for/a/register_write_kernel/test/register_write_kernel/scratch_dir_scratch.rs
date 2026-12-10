pub(crate) fn scratch_dirScratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("embedding_output_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
