use crate::a::lock::lock;
use crate::g::lane_pool::LanePool;

impl LanePool {
    pub(crate) fn idle_lanes(&self) -> usize {
        lock(&self.idle).len()
    }
}
