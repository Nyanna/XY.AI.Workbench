#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeFilter {
    /// Lowercase file extensions without the leading dot. Empty allows all extensions.
    pub extensions: Vec<String>,
    pub max_file_bytes: u64,
    /// Directory names skipped at any depth.
    pub skip_dirs: Vec<String>,
    pub follow_symlinks: bool,
}
