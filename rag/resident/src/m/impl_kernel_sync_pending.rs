use crate::k::kernel_sync::KernelSync;
use crate::e::lane::Lane;
use crate::i::lane_state::LaneState;
use crate::f::lane_key::lane_key;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Acquire;

impl KernelSync {
    pub(crate) fn pending(&self, lane: &Lane) -> usize {
        self.lane_state(lane_key(lane))
            .map(|s| s.live.load(Acquire))
            .unwrap_or(0)
    }
}
