use crate::f::idle_lane::IdleLane;
use crate::b::lane_config::LaneConfig;
use std::sync::Mutex;
use std::time::Duration;
use std::vec::Vec;

/// Lanes created on demand. The most recently used free lane is taken first; free lanes unused
/// for longer than `idle_ttl` are dropped.
pub(crate) struct LanePool {
    pub(crate) config: LaneConfig,
    /// Least recently used at the bottom, most recently used on top.
    pub(crate) idle: Mutex<Vec<IdleLane>>,
    pub(crate) idle_ttl: Duration,
}
