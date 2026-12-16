use crate::a::layout_error::LayoutError::DimOutOfRange;
use crate::a::layout_error::LayoutError::NarrowOutOfRange;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use std::clone::Clone;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl LayoutLayout {
    pub(crate) fn narrow(&self, dim: usize, start: usize, len: usize) -> Result<LayoutLayout, LayoutError> {
        let rank = self.rank();
        if dim >= rank {
            return Err(DimOutOfRange { dim, rank });
        }
        let size = self.shape[dim];
        match start.checked_add(len) {
            Some(end) if end <= size => {}
            _ => {
                return Err(NarrowOutOfRange {
                    dim,
                    start,
                    len,
                    size,
                })
            }
        }
        let mut out = self.clone();
        out.shape[dim] = len;
        Ok(out)
    }
}

#[cfg(test)]
#[path = "test/impl_layout_layout_narrow.rs"]
mod tests;
