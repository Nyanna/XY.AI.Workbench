use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::pending_flag::PendingFlag;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::warmup_launches::WARMUP_LAUNCHES;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_gpu::fixture_withGpu;
use std::sync::Arc;

#[test]
fn deviation_is_never_interrupted() {
    let flag = PendingFlag::new();
    flag.set(true);
    let fx = fixture_withGpu(20_000.0, Arc::new(flag));
    assert!(
        matches!(fx.gpu.deviation(& comboGpu("2")).unwrap(), DeviationOutcome::Measured { ..
        })
    );
    assert!(fx.warmed());
    assert_eq!(fx.launches(), WARMUP_LAUNCHES + 1);
}
