use crate::a::lock::lock;
use crate::e::lane::Lane;
use crate::f::idle_lane::IdleLane;
use crate::g::lane_pool::LanePool;
use std::iter::Iterator;
use std::time::Instant;
impl LanePool {
    /// Puts `lane` on top and drops the free lanes unused for longer than `idle_ttl`.
    pub(crate) fn give_back(&self, lane: Lane, now: Instant) {
        let mut idle = lock(&self.idle);
        idle.push(IdleLane { lane, last_used: now });
        let expired = idle
            .iter()
            .take_while(|l| now.saturating_duration_since(l.last_used) > self.idle_ttl)
            .count();
        idle.drain(..expired);
    }
}
#[cfg(test)]
#[path = "test/impl_lane_pool_give_back.rs"]
mod tests;
