use crate::f::idle_lane::IdleLane;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::g::lane_pool::LanePool;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;

impl LanePool {
    /// The most recently used free lane, or a new one. Never waits.
    pub(crate) fn take(&self) -> Lane {
        let reused = lock(&self.idle).pop();
        match reused {
            Some(idle) => idle.lane,
            None => Lane::new(self.config.clone(), None),
        }
    }
}
