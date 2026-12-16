use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::taken_via::TakenVia::Callback;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::c::mock_event_control::MockEventControl;
use std::option::Option::None;
use std::result::Result::Ok;

pub(crate) fn lane_with_tag(tag: u64) -> FinishedLane {
    FinishedLane {
        lane: Lane::new(LaneConfig::preset(Query, Cpu), None),
        event: Event::mock().0,
        tag,
        result: Ok(()),
        via: Callback,
    }
}
