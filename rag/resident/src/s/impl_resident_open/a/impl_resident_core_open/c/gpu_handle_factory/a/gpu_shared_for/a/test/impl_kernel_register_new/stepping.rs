use crate::a::clock::Clock;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::step_clock_gpu::StepClockGpu;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

/// Each clock call advances 10 ms, so the 100 ms warm-up takes 10 launches.
pub(crate) fn stepping() -> Arc<dyn Clock> {
    Arc::new(StepClockGpu {
        now: AtomicU64::new(0),
        step: 10_000_000,
    })
}
