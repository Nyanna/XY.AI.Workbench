use crate::a::length_mismatch::LengthMismatch;
use std::fmt;

impl fmt::Display for LengthMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "length mismatch: {} vs {}", self.left, self.right)
    }
}
