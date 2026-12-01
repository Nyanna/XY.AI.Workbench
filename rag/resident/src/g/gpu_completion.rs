use crate::f::entry_gpu::EntryGpu;
use crate::b::subengine_notifier::SubengineNotifier;
use std::sync::Mutex;
use std::vec::Vec;

/// Tracker of in-flight lanes.
pub(crate) struct GpuCompletion {
    pub(crate) entries: Mutex<Vec<EntryGpu>>,
    pub(crate) notifier: SubengineNotifier,
}
