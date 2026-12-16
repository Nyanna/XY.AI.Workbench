use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_stream_gpu_measurer::MockStreamGpuMeasurer;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::lane_kind::LaneKind::Query;
use std::boxed::Box;
use std::option::Option::Some;

pub(crate) fn laneGpuMeasurer() -> Lane {
    Lane::new(
        LaneConfig::preset(Query, Gpu(0)),
        Some(Box::new(MockStreamGpuMeasurer)),
    )
}
