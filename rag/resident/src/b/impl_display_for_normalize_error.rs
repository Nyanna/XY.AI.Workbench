use crate::a::normalize_error::NormalizeError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for NormalizeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "normalization failed: {}", self.0)
    }
}
