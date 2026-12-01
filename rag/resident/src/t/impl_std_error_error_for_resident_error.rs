use crate::t::resident_error::ResidentError;
use std::error::Error;

impl Error for ResidentError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ResidentError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_std_error_error_for_resident_error.rs"]
mod tests;
