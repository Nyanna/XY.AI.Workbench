use crate::a::layout_error::LayoutError::RankMismatch;
use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl LayoutLayout {
    pub(crate) fn new(shape: Vec<usize>, strides: Vec<usize>, dtype: DTypeD) -> Result<LayoutLayout, LayoutError> {
        if shape.len() != strides.len() {
            return Err(RankMismatch {
                shape_rank: shape.len(),
                strides_rank: strides.len(),
            });
        }
        Ok(LayoutLayout {
            shape,
            strides,
            dtype,
        })
    }
}

#[cfg(test)]
#[path = "test/impl_layout_layout_new.rs"]
mod tests;
