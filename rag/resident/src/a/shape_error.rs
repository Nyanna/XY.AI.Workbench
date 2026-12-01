use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ShapeError {
    ZeroDim,
    EmptyData,
    NotMultipleOfDim { len: usize, dim: u32 },
    DimMismatch { expected: u32, got: u32 },
}
