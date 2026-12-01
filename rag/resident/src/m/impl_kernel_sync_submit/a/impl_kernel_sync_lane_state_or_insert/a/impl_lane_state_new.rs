use crate::h::entry_kernel::EntryKernel;
use crate::i::lane_state::LaneState;
use crossbeam_queue::SegQueue;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

impl LaneState {
    pub(crate) fn new() -> Self {
        Self {
            queue: SegQueue::new(),
            live: Arc::new(AtomicUsize::new(0)),
            open: AtomicBool::new(false),
        }
    }
}
