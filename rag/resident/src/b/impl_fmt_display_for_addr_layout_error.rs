use crate::a::addr_layout_error::AddrLayoutError;
use std::fmt;

impl fmt::Display for AddrLayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddrLayoutError::Overflow => {
                write!(f, "address arithmetic overflow while building layout")
            }
            AddrLayoutError::TooManyEntries => {
                write!(f, "more than u32::MAX slots requested")
            }
            AddrLayoutError::Overlap => write!(f, "extents overlap"),
            AddrLayoutError::CountMismatch { expected, got } => {
                write!(f, "entry id count mismatch: expected {expected}, got {got}")
            }
            AddrLayoutError::ZeroStride => {
                write!(f, "fixed layout stride must be non-zero")
            }
        }
    }
}
