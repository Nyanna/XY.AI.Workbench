use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::normalize_error::NormalizeError;

impl Display for NormalizeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "normalization failed: {}", self.0)
    }
}
