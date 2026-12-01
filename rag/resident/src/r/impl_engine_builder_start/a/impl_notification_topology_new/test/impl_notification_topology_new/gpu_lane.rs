use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::mock_stream_lane::MockStreamLane;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub(crate) fn gpu_lane(done: &Arc<AtomicBool>, fail: &Arc<AtomicBool>) -> Lane {
    let stream = MockStreamLane {
        done: done.clone(),
        fail: fail.clone(),
    };
    Lane::new(
        LaneConfig::preset(LaneKind::Query, DeviceHandle::Gpu(0)),
        Some(Box::new(stream)),
    )
}
