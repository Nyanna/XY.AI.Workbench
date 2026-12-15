use crate::c::access_region::AccessRegion;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use std::clone::Clone;
use std::result::Result;

impl TensorRef {
    pub(crate) fn transpose(
        &self,
        dim1: usize,
        dim2: usize,
    ) -> Result<TensorRef, TensorRefError> {
        let layout = self.layout.transpose(dim1, dim2)?;
        TensorRef::with_offset(self.region.clone(), layout, self.offset_bytes)
    }
}
