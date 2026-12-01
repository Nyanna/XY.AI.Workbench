use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::counting_materialization::CountingMaterialization;
use crate::e::device_result::DeviceResult;
use crate::b::layout::Layout;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::handle_materialization::handleMaterialization;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn deviceMaterialization(backend: &Arc<CountingMaterialization>, layout: Layout) -> DeviceResult {
    let region = AccessRegion::new(backend.clone());
    DeviceResult::new(handleMaterialization(), TensorRef::new(region, layout).unwrap())
}
