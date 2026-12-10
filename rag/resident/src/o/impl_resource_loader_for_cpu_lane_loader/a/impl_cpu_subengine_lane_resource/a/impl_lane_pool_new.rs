use crate::f::idle_lane::IdleLane;
use crate::b::lane_config::LaneConfig;
use crate::g::lane_pool::LanePool;
use std::sync::Mutex;
use std::time::Duration;
use std::vec::Vec;

impl LanePool {
    pub(crate) fn new(config: LaneConfig, idle_ttl: Duration) -> Self {
        Self {
            config,
            idle: Mutex::new(Vec::new()),
            idle_ttl,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_lane_pool_new.rs"]
mod tests;
