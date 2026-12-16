use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::lane_kind::LaneKind::Query;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use std::option::Option::None;

pub(crate) fn laneGpuCompletion() -> Lane {
    Lane::new(LaneConfig::preset(Query, Cpu), None)
}
