use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LayoutError {
    UnsupportedDType { dtype: String, source: String },
    RankMismatch { shape_rank: usize, strides_rank: usize },
    DimOutOfRange { dim: usize, rank: usize },
    NarrowOutOfRange { dim: usize, start: usize, len: usize, size: usize },
}
