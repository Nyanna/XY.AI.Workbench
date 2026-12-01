use crate::a::shape_error::ShapeError;
use std::fmt;

impl fmt::Display for ShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShapeError::ZeroDim => write!(f, "dimension must not be zero"),
            ShapeError::EmptyData => write!(f, "query data must not be empty"),
            ShapeError::NotMultipleOfDim { len, dim } => {
                write!(f, "data length {len} is not a multiple of dimension {dim}")
            }
            ShapeError::DimMismatch { expected, got } => {
                write!(f, "dimension mismatch: expected {expected}, got {got}")
            }
        }
    }
}
