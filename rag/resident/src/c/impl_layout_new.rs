use crate::a::d_type::DType;
use crate::b::layout::Layout;
use crate::a::layout_error::LayoutError;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::layout_error::LayoutError::RankMismatch;

impl Layout {
    pub(crate) fn new(shape: Vec<usize>, strides: Vec<usize>, dtype: DType) -> Result<Layout, LayoutError> {
        if shape.len() != strides.len() {
            return Err(RankMismatch {
                shape_rank: shape.len(),
                strides_rank: strides.len(),
            });
        }
        Ok(Layout {
            shape,
            strides,
            dtype,
        })
    }
}

#[cfg(test)]
#[path = "test/impl_layout_new.rs"]
mod tests;
