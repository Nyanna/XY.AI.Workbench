use crate::a::clock::Clock;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::step_clock_gpu::StepClockGpu;
use std::sync::atomic::Ordering;

impl Clock for StepClockGpu {
    fn now_ns(&self) -> u64 {
        self.now.fetch_add(self.step, Ordering::SeqCst)
    }
}
