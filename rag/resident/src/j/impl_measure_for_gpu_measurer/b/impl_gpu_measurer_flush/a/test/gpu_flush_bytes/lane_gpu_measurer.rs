use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_stream_gpu_measurer::MockStreamGpuMeasurer;
use std::boxed::Box;
use std::option::Option::Some;

pub(crate) fn laneGpuMeasurer() -> Lane {
    Lane::new(
        LaneConfig::preset(LaneKind::Query, DeviceHandle::Gpu(0)),
        Some(Box::new(MockStreamGpuMeasurer)),
    )
}
