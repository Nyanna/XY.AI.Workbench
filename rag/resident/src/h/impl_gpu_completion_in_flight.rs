use crate::f::entry_gpu::EntryGpu;
use crate::g::gpu_completion::GpuCompletion;
use crate::a::lock::lock;

impl GpuCompletion {
    /// Number of tracked lanes not yet taken.
    pub(crate) fn in_flight(&self) -> usize {
        lock(&self.entries).len()
    }
}
