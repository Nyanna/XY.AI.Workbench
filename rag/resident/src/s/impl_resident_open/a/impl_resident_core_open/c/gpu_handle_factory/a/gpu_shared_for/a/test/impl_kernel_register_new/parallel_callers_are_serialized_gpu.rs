use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::warmup_launches::WARMUP_LAUNCHES;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn parallel_callers_are_serializedGpu() {
    let fx = Arc::new(fixtureGpuMeasurer());
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let fx = Arc::clone(&fx);
            std::thread::spawn(move || fx.gpu.deviation(&comboGpu("2")).unwrap())
        })
        .collect();
    for h in handles {
        assert!(matches!(h.join().unwrap(), DeviationOutcome::Measured { .. }));
    }
    assert_eq!(fx.launches(), WARMUP_LAUNCHES + 4);
}
