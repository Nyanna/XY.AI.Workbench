use crate::a::device_handle::DeviceHandle;
use crate::a::lane_kind::LaneKind;
use crate::a::priority::Priority;
use std::clone::Clone;

#[derive(Clone, Debug)]
pub(crate) struct LaneConfig {
    pub(crate) kind: LaneKind,
    pub(crate) device: DeviceHandle,
    pub(crate) priority: Priority,
    pub(crate) param_block_size: usize,
    pub(crate) workspace_size: usize,
}
