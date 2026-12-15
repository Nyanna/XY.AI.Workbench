use std::fmt::{Display, Formatter, Result};
use super::model::{CONFLICTS_FILE, RustirError};
use super::model::RustirError::{InvalidExport, Io, NameConflicts, NotFound, Parse, TargetNotEmpty, Usage};
impl Display for RustirError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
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
#[cfg(test)]
#[path = "test/display.rs"]
mod tests;
