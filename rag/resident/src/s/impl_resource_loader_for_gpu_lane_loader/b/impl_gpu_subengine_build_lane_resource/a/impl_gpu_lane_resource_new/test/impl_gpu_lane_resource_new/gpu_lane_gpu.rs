use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::mock_stream_lane::MockStreamLane;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;

pub(crate) fn gpu_laneGpu(done: &Arc<AtomicBool>, fail: &Arc<AtomicBool>) -> Lane {
    let stream = MockStreamLane {
        done: done.clone(),
        fail: fail.clone(),
    };
    Lane::new(
        LaneConfig::preset(Query, GpuHandle(0)),
        Some(Box::new(stream)),
    )
}
