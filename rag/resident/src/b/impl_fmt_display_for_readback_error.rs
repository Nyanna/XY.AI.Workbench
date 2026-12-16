use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::readback_error::ReadbackError;
use std::fmt;

impl Display for ReadbackError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "readback failed: {}", self.0)
    }
}
