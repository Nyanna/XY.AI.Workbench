use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::a::never_pending::NeverPending;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_gpu::fixture_withGpu;
use std::sync::Arc;

/// One pass takes 1 ms: a single launch per repetition, 10 repetitions, 5 per group.
pub(crate) fn fixtureGpuMeasurer() -> FxGpu {
    fixture_withGpu(20_000.0, Arc::new(NeverPending))
}
