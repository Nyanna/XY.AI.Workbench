#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::pending_from_gpu::PendingFromGpu;
use crate::a::pending_tasks::PendingTasks;
use std::sync::atomic::Ordering;

impl PendingTasks for PendingFromGpu {
    fn productive_waiting(&self) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst) + 1 >= self.from
    }
}
