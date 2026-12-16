use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::length_mismatch::LengthMismatch;
use std::fmt;

impl Display for LengthMismatch {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "length mismatch: {} vs {}", self.left, self.right)
    }
}
