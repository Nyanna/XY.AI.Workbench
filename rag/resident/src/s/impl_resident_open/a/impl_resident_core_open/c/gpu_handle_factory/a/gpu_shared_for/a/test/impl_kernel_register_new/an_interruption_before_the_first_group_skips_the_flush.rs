use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::pending_from_gpu::PendingFromGpu;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_gpu::fixture_withGpu;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

#[test]
fn an_interruption_before_the_first_group_skips_the_flush() {
    let pending = Arc::new(PendingFromGpu {
        calls: AtomicUsize::new(0),
        from: 1,
    });
    let fx = fixture_withGpu(20_000.0, pending);
    fx.gpu.deviation(&comboGpu("2")).unwrap();
    let before = fx.launches();
    assert_eq!(fx.gpu.time_probe(& comboGpu("2")).unwrap(), TimeProbe::Interrupted);
    assert_eq!(fx.launches(), before + 1);
    assert_eq!(fx.flushes(), 0);
}
