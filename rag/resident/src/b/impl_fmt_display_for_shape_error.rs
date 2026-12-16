use crate::a::shape_error::ShapeError::DimMismatch;
use crate::a::shape_error::ShapeError::EmptyData;
use crate::a::shape_error::ShapeError::NotMultipleOfDim;
use crate::a::shape_error::ShapeError::ZeroDim;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::shape_error::ShapeError;
use std::fmt;

impl Display for ShapeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            ZeroDim => write!(f, "dimension must not be zero"),
            EmptyData => write!(f, "query data must not be empty"),
            NotMultipleOfDim { len, dim } => {
                write!(f, "data length {len} is not a multiple of dimension {dim}")
            }
            DimMismatch { expected, got } => {
                write!(f, "dimension mismatch: expected {expected}, got {got}")
            }
        }
    }
}
