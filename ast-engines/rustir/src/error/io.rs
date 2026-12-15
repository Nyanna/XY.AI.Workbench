use std::io::Error;
use super::model::RustirError;
use super::model::RustirError::Io;
impl From<Error> for RustirError {
    fn from(error: Error) -> Self {
        Io(error.to_string())
    }
}
#[cfg(test)]
#[path = "test/io.rs"]
mod tests;
