use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_stream_gpu_measurer::MockStreamGpuMeasurer;
use std::boxed::Box;
use std::option::Option::Some;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;

pub(crate) fn laneGpuMeasurer() -> Lane {
    Lane::new(
        LaneConfig::preset(Query, GpuHandle(0)),
        Some(Box::new(MockStreamGpuMeasurer)),
    )
}
