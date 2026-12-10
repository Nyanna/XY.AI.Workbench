use crate::d::bench_error::BenchError;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::reference_cache::ReferenceCache;
use crate::c::workload::Workload;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use std::ops::Deref;
use std::sync::Arc;

#[test]
fn reference_is_cached_per_query_count() {
    let fx = fixtureGpuMeasurer();
    fx.gpu.deviation(&comboGpu("2")).unwrap();
    let first = fx.gpu.references.get(&fx.gpu.workload, 2).unwrap();
    fx.gpu.deviation(&comboGpu("2")).unwrap();
    let second = fx.gpu.references.get(&fx.gpu.workload, 2).unwrap();
    assert!(Arc::ptr_eq(& first, & second));
    assert_eq!(* first, fx.gpu.workload.reference_scores(2).unwrap());
}
