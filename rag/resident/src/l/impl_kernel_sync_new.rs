use crate::k::kernel_sync::KernelSync;
use crate::i::lane_state::LaneState;
use arc_swap::ArcSwap;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;

impl KernelSync {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            capacity,
            lanes: ArcSwap::from_pointee(HashMap::new()),
            register_guard: Mutex::new(()),
            closed: AtomicBool::new(false),
        }
    }
}
