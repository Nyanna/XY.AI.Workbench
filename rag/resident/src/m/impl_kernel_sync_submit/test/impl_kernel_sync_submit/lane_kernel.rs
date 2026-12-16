use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use std::option::Option::None;

pub(crate) fn laneKernel() -> Lane {
    Lane::new(LaneConfig::preset(LaneKind::Update, DeviceHandle::Cpu), None)
}
