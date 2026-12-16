use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use crate::a::layout_error::LayoutError::DimOutOfRange;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl LayoutLayout {
    pub(crate) fn transpose(&self, dim1: usize, dim2: usize) -> Result<LayoutLayout, LayoutError> {
        let rank = self.rank();
        for dim in [dim1, dim2] {
            if dim >= rank {
                return Err(DimOutOfRange { dim, rank });
            }
        }
        let mut out = self.clone();
        out.shape.swap(dim1, dim2);
        out.strides.swap(dim1, dim2);
        Ok(out)
    }
}

#[cfg(test)]
#[path = "test/impl_layout_layout_transpose.rs"]
mod tests;
