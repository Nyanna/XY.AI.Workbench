use crate::a::lock::lock;
use crate::e::lane::Lane;
use crate::g::lane_pool::LanePool;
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
#[cfg(test)]
#[path = "test/impl_lane_pool_take.rs"]
mod tests;
