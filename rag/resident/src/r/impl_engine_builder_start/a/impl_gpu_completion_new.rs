use crate::f::entry_gpu::EntryGpu;
use crate::g::gpu_completion::GpuCompletion;
use crate::b::subengine_notifier::SubengineNotifier;
use std::sync::Mutex;
use std::vec::Vec;

impl GpuCompletion {
    pub(crate) fn new(notifier: SubengineNotifier) -> Self {
        Self {
            entries: Mutex::new(Vec::new()),
            notifier,
        }
    }
}
