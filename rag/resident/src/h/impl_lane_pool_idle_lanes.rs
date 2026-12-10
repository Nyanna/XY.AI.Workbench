use crate::f::idle_lane::IdleLane;
use crate::g::lane_pool::LanePool;
use crate::a::lock::lock;

impl LanePool {
    pub(crate) fn idle_lanes(&self) -> usize {
        lock(&self.idle).len()
    }
}
