use crate::a::device_handle::DeviceHandle;
use crate::a::lane_kind::LaneKind;
use crate::b::lane_config::LaneConfig;
use crate::e::lane::Lane;

pub(crate) fn test_lane() -> Lane {
    Lane::new(LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu), None)
}
