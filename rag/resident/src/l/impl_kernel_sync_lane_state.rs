use crate::k::kernel_sync::KernelSync;
use crate::i::lane_state::LaneState;
use std::option::Option;
use std::sync::Arc;

impl KernelSync {
    pub(crate) fn lane_state(&self, key: usize) -> Option<Arc<LaneState>> {
        self.lanes.load().get(&key).cloned()
    }
}
