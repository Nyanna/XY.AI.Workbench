use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::c::mock_event_control::MockEventControl;
use std::option::Option::None;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::lane_kind::LaneKind::Query;

pub(crate) fn submitWorker(gc: &GpuCompletion, tag: u64) -> MockEventControl {
    let (event, ctl) = Event::mock();
    let lane = Lane::new(LaneConfig::preset(Query, CpuHandle), None);
    let _cb = gc.submit(lane, event, tag);
    ctl
}
