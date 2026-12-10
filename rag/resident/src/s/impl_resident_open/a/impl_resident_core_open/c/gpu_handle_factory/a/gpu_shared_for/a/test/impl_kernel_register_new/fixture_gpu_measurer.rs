#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::a::never_pending::NeverPending;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_gpu::fixture_withGpu;
use std::sync::Arc;

/// One pass takes 1 ms: a single launch per repetition, 10 repetitions, 5 per group.
pub(crate) fn fixtureGpuMeasurer() -> FxGpu {
    fixture_withGpu(20_000.0, Arc::new(NeverPending))
}
