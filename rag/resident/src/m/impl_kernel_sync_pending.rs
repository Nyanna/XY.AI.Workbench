use crate::k::kernel_sync::KernelSync;
use crate::e::lane::Lane;
use crate::i::lane_state::LaneState;
use crate::f::lane_key::lane_key;
use std::sync::atomic::Ordering;

impl KernelSync {
    pub(crate) fn pending(&self, lane: &Lane) -> usize {
        self.lane_state(lane_key(lane))
            .map(|s| s.live.load(Ordering::Acquire))
            .unwrap_or(0)
    }
}
