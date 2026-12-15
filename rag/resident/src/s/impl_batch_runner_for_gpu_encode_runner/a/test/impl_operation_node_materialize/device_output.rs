use crate::c::access_region::AccessRegion;
use crate::a::arena_kind::ArenaKind;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::bytes_struct::BytesBytes;
use crate::a::d_type::DTypeD;
use crate::e::device_result::DeviceResult;
use crate::a::generation::Generation;
use crate::b::layout::LayoutLayout;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::f::step_output::StepOutput;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use std::sync::Arc;
use std::sync::Mutex;
use crate::a::arena_kind::ArenaKind::Workspace;
use crate::f::step_output::StepOutput::Device;

pub(crate) fn device_output() -> StepOutput {
    let region = AccessRegion::new(Arc::new(BytesBytes(Mutex::new(vec![0; 16]))));
    let handle = RegionHandle::new(Workspace, 0, 16, Generation(1)).unwrap();
    let tensor = TensorRef::new(region, LayoutLayout::contiguous(&[4], DTypeD::F32)).unwrap();
    Device(DeviceResult::new(handle, tensor))
}
