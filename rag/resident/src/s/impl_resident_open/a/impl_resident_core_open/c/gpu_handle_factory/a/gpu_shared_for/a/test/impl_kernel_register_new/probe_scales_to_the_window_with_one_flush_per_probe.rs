use crate::c::combination::Combination;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::plan::Plan;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::warmup_launches::WARMUP_LAUNCHES;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;

#[test]
fn probe_scales_to_the_window_with_one_flush_per_probe() {
    let fx = fixtureGpuMeasurer();
    let probe = fx.gpu.time_probe(&comboGpu("4")).unwrap();
    assert_eq!(probe, TimeProbe::Time(1_000_000.0 / 4.0));
    assert_eq!(fx.launches(), WARMUP_LAUNCHES + 1 + 10);
    assert_eq!(fx.flushes(), 1);
    assert_eq!(
        fx.plans(), vec![Plan { reps : 10, slots_per_launch : 50, group_reps : 5 }]
    );
    let again = fx.gpu.time_probe(&comboGpu("4")).unwrap();
    assert_eq!(again, probe);
    assert_eq!(fx.launches(), WARMUP_LAUNCHES + 1 + 10 + 10);
    assert_eq!(fx.flushes(), 2);
    assert_eq!(fx.plans().len(), 1);
}
