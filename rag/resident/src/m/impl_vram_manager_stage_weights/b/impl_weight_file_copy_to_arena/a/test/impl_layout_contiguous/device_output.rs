use crate::c::access_region::AccessRegion;
use crate::a::arena_kind::ArenaKind;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::bytes_struct::Bytes;
use crate::a::d_type::DType;
use crate::e::device_result::DeviceResult;
use crate::a::generation::Generation;
use crate::b::layout::Layout;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::f::step_output::StepOutput;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) fn device_output() -> StepOutput {
    let region = AccessRegion::new(Arc::new(Bytes(Mutex::new(vec![0; 16]))));
    let handle = RegionHandle::new(ArenaKind::Workspace, 0, 16, Generation(1)).unwrap();
    let tensor = TensorRef::new(region, Layout::contiguous(&[4], DType::F32)).unwrap();
    StepOutput::Device(DeviceResult::new(handle, tensor))
}
