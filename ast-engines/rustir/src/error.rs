use std::path::PathBuf;
use self::Error::{InvalidExport, Io, NameConflicts, NotFound, Parse, TargetNotEmpty, Usage};
use std::error::Error as StdError;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::io::Error as IoError;
use std::result::Result as StdResult;
pub const CONFLICTS_FILE: &str = "name-conflicts.yaml";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameConflict {
    pub name: String,
    pub files: Vec<PathBuf>,
    pub external_paths: Vec<String>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Usage(String),
    NotFound(PathBuf),
    Io(String),
    Parse { path: PathBuf, message: String },
    NameConflicts(Vec<NameConflict>),
    TargetNotEmpty(PathBuf),
    InvalidExport { name: String, target: String },
}
pub type Result<T> = StdResult<T, Error>;
impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Usage(message) => write!(f, "usage error: {message}"),
            NotFound(path) => write!(f, "not found: {}", path.display()),
            Io(message) => write!(f, "io error: {message}"),
            Parse { path, message } => {
                write!(f, "parse error in {}: {message}", path.display())
            }
            NameConflicts(conflicts) => {
                write!(f, "{} name conflict(s), see {CONFLICTS_FILE}", conflicts.len())
            }
            InvalidExport { name, target } => {
                write!(
                    f,
                    "cannot render root export `{name}`: target `{target}` is missing or unsupported"
                )
            }
            TargetNotEmpty(path) => {
                write!(f, "target directory is not empty: {}", path.display())
            }
        }
    }
}
impl StdError for Error {}
impl From<IoError> for Error {
    fn from(error: IoError) -> Self {
        Io(error.to_string())
    }
}
#[cfg(test)]
#[path = "test/error.rs"]
mod tests;
