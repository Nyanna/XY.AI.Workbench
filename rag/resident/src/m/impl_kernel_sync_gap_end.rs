use crate::k::kernel_sync::KernelSync;
use crate::e::lane::Lane;
use crate::i::lane_state::LaneState;
use crate::f::lane_key::lane_key;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Release;

impl KernelSync {
    pub(crate) fn gap_end(&self, lane: &Lane) {
        if let Some(state) = self.lane_state(lane_key(lane)) {
            state.open.store(false, Release);
        }
    }
}
