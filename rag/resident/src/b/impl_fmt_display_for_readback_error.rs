use crate::a::readback_error::ReadbackError;
use std::fmt;

impl fmt::Display for ReadbackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "readback failed: {}", self.0)
    }
}
