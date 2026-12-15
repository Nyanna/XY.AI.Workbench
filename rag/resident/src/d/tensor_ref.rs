use crate::c::access_region::AccessRegion;
use crate::b::layout_layout::LayoutLayout;
use std::clone::Clone;

/// Tensor reference: region, layout and the byte offset of the origin inside the region.
#[derive(Debug, Clone)]
pub(crate) struct TensorRef {
    pub(crate) region: AccessRegion,
    pub(crate) layout: LayoutLayout,
    pub(crate) offset_bytes: usize,
    pub(crate) end_bytes: usize,
}

#[cfg(test)]
#[path = "test/tensor_ref.rs"]
mod tests;
