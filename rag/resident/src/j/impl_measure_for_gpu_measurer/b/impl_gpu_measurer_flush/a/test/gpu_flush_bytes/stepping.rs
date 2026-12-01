use crate::a::clock::Clock;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::step_clock_gpu::StepClockGpu;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

/// Each clock call advances 10 ms, so the 100 ms warm-up takes 10 launches.
pub(crate) fn stepping() -> Arc<dyn Clock> {
    Arc::new(StepClockGpu {
        now: AtomicU64::new(0),
        step: 10_000_000,
    })
}
