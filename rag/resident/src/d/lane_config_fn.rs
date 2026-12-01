use crate::a::device_handle::DeviceHandle;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;

pub(crate) fn lane_config(
    kind: LaneKind,
    device: DeviceHandle,
    workspace_bytes: usize,
) -> LaneConfig {
    let mut cfg = LaneConfig::preset(kind, device);
    cfg.workspace_size = workspace_bytes;
    cfg
}
