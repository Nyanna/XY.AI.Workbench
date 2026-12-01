use crate::h::entry_kernel::EntryKernel;
use crate::k::kernel_sync::KernelSync;
use crate::i::lane_state::LaneState;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

impl KernelSync {
    pub(crate) fn close(&self) {
        self.closed.store(true, Ordering::Release);
        let registry = self.lanes.load_full();
        for state in registry.values() {
            while let Some(entry) = state.queue.pop() {
                entry.try_cancel();
            }
        }
    }
}
