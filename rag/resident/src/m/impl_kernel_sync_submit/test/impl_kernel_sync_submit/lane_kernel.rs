use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::lane_kind::LaneKind::Update;
use std::option::Option::None;

pub(crate) fn laneKernel() -> Lane {
    Lane::new(LaneConfig::preset(Update, Cpu), None)
}
