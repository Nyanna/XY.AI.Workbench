use crate::a::length_mismatch::LengthMismatch;
use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for LengthMismatch {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "length mismatch: {} vs {}", self.left, self.right)
    }
}
