use std::error::Error;
use std::path::PathBuf;
pub const CONFLICTS_FILE: &str = "name-conflicts.yaml";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameConflict {
    pub name: String,
    pub files: Vec<PathBuf>,
    pub external_paths: Vec<String>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum RustirError {
    Usage(String),
    NotFound(PathBuf),
    Io(String),
    Parse { path: PathBuf, message: String },
    NameConflicts(Vec<NameConflict>),
    TargetNotEmpty(PathBuf),
    InvalidExport { name: String, target: String },
}
pub type RustirResult<T> = Result<T, RustirError>;
impl Error for RustirError {}
#[cfg(test)]
#[path = "test/model.rs"]
mod tests;
