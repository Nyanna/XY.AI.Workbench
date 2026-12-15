use crate::a::addr_layout_error::AddrLayoutError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for AddrLayoutError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Overflow => {
                write!(f, "address arithmetic overflow while building layout")
            }
            TooManyEntries => {
                write!(f, "more than u32::MAX slots requested")
            }
            Overlap => write!(f, "extents overlap"),
            CountMismatch { expected, got } => {
                write!(f, "entry id count mismatch: expected {expected}, got {got}")
            }
            ZeroStride => {
                write!(f, "fixed layout stride must be non-zero")
            }
        }
    }
}
