use crate::b::tensor_ref_error::TensorRefError::ExceedsRegion;
use crate::c::access_region::AccessRegion;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result;

impl TensorRef {
    pub(crate) fn narrow(
        &self,
        dim: usize,
        start: usize,
        len: usize,
    ) -> Result<TensorRef, TensorRefError> {
        let layout = self.layout.narrow(dim, start, len)?;
        let overflow = ExceedsRegion {
            required_end: usize::MAX,
            region_len: self.region.len(),
        };
        if self.layout.strides()[dim].checked_mul(start).is_none() {
            return Err(overflow);
        }
        let delta = self.layout.narrow_offset_bytes(dim, start)?;
        let offset = self.offset_bytes.checked_add(delta).ok_or(overflow)?;
        TensorRef::with_offset(self.region.clone(), layout, offset)
    }
}
