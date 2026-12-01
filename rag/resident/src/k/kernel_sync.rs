use crate::j::registry::Registry;
use arc_swap::ArcSwap;
use parking_lot::Mutex;
use std::sync::atomic::AtomicBool;

pub(crate) struct KernelSync {
    pub(crate) capacity: usize,
    pub(crate) lanes: ArcSwap<Registry>,
    pub(crate) register_guard: Mutex<()>,
    pub(crate) closed: AtomicBool,
}
