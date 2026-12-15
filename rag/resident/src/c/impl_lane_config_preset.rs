use crate::a::device_handle::DeviceHandle;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::a::priority::Priority;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::priority::Priority::High;
use crate::a::priority::Priority::Normal;

impl LaneConfig {
    pub(crate) fn preset(kind: LaneKind, device: DeviceHandle) -> LaneConfig {
        let priority = match kind {
            Query => High,
            _ => Normal,
        };
        LaneConfig {
            kind,
            device,
            priority,
            param_block_size: 256,
            workspace_size: 0,
        }
    }
}
