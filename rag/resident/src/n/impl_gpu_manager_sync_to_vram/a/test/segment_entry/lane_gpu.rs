use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::mock_stream_gpu::MockStreamGpu;
use std::boxed::Box;
use std::option::Option::Some;

pub(crate) fn laneGpu() -> Lane {
    Lane::new(
        LaneConfig::preset(LaneKind::Query, DeviceHandle::Gpu(0)),
        Some(Box::new(MockStreamGpu)),
    )
}
