use crate::c::combination::Combination;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::pending_flag::PendingFlag;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::warmup_launches::WARMUP_LAUNCHES;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_gpu::fixture_withGpu;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn an_interrupted_warm_up_starts_over() {
    let flag = PendingFlag::new();
    let fx = fixture_withGpu(20_000.0, Arc::new(flag.clone()));
    flag.set(true);
    assert_eq!(fx.gpu.time_probe(& comboGpu("2")).unwrap(), TimeProbe::Interrupted);
    assert!(! fx.warmed());
    assert_eq!(fx.launches(), 1);
    assert_eq!(fx.flushes(), 0);
    flag.set(false);
    assert!(matches!(fx.gpu.time_probe(& comboGpu("2")).unwrap(), TimeProbe::Time(_)));
    assert!(fx.warmed());
    assert_eq!(fx.launches(), 1 + WARMUP_LAUNCHES + 1 + 10);
}
