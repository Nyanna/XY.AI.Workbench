#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fx_gpu::FxGpu;
use crate::a::never_pending::NeverPending;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fixture_with_gpu::fixture_withGpu;
use std::sync::Arc;

/// One pass takes 1 ms: a single launch per repetition, 10 repetitions, 5 per group.
pub(crate) fn fixtureGpuMeasurer() -> FxGpu {
    fixture_withGpu(20_000.0, Arc::new(NeverPending))
}
