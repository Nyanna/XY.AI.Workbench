use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use crate::a::layout_error::LayoutError::DimOutOfRange;
use crate::a::layout_error::LayoutError::NarrowOutOfRange;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl LayoutLayout {
    pub(crate) fn narrow_offset_bytes(&self, dim: usize, start: usize) -> Result<usize, LayoutError> {
        let rank = self.rank();
        if dim >= rank {
            return Err(DimOutOfRange { dim, rank });
        }
        let size = self.shape[dim];
        if start > size {
            return Err(NarrowOutOfRange {
                dim,
                start,
                len: 0,
                size,
            });
        }
        Ok(start * self.strides[dim])
    }
}

#[cfg(test)]
#[path = "test/impl_layout_layout_narrow_offset_bytes.rs"]
mod tests;
