use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::name::Name;
use crate::a::plan::Plan;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::warmup_launches::WARMUP_LAUNCHES;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use crate::c::tile_size::tile_size;

#[test]
fn plans_are_kept_per_combination_and_query_count() {
    let fx = fixtureGpuMeasurer();
    fx.gpu.time_probe(&comboGpu("2")).unwrap();
    fx.gpu.time_probe(&comboGpu("3")).unwrap();
    let other = comboGpu("2").with(crate::c::tile_size::tile_size(), "64").unwrap();
    fx.gpu.time_probe(&other).unwrap();
    assert_eq!(fx.plans().len(), 3);
    assert_eq!(fx.launches(), WARMUP_LAUNCHES + 3 * 11);
}
