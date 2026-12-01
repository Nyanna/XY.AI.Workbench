use crate::a::shape_source::ShapeSource;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CpuComputeError {
    InvalidDim,
    RangeOutOfBounds { start: usize, end: usize, slots: usize },
    Shape { what: ShapeSource, len: usize, dim: usize },
}
