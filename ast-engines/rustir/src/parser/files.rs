use std::path::{Path, PathBuf};
use crate::error::RustirResult;
use std::fs::read_dir;
pub fn source_files(root: &Path) -> RustirResult<Vec<PathBuf>> {
    let mut files = Vec::new();
    walk_dir(root, root, &mut files)?;
    files.sort();
    Ok(files)
}
fn walk_dir(dir: &Path, root: &Path, out: &mut Vec<PathBuf>) -> RustirResult<()> {
    for entry in read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            let consumer = dir == root
                && matches!(
                    path.file_name().and_then(| name | name.to_str()), Some("examples" |
                    "tests" | "benches")
                );
            if !consumer && !is_skipped_dir(&path) {
                walk_dir(&path, root, out)?;
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            out.push(path);
        }
    }
    Ok(())
}
fn is_skipped_dir(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    name.starts_with('.') || name == "target" || path.join("Cargo.toml").is_file()
}
#[cfg(test)]
#[path = "test/files.rs"]
mod tests;
