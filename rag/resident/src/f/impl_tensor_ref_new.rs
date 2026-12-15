use crate::c::access_region::AccessRegion;
use crate::b::layout_layout::LayoutLayout;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use std::result::Result;

impl TensorRef {
    pub(crate) fn new(
        region: AccessRegion,
        layout: LayoutLayout,
    ) -> Result<TensorRef, TensorRefError> {
        TensorRef::with_offset(region, layout, 0)
    }
}
