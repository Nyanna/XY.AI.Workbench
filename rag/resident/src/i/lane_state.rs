use crate::h::entry_kernel::EntryKernel;
use crossbeam_queue::SegQueue;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

pub(crate) struct LaneState {
    pub(crate) queue: SegQueue<Arc<EntryKernel>>,
    pub(crate) live: Arc<AtomicUsize>,
    pub(crate) open: AtomicBool,
}
