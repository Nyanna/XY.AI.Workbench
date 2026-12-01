use crate::a::layout_error::LayoutError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TensorRefError {
    Layout(LayoutError),
    /// The byte range occupied by the layout (offset included) is not inside the region.
    ExceedsRegion { required_end: usize, region_len: usize },
}

#[cfg(test)]
#[path = "test/tensor_ref_error.rs"]
mod tests;
