use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use crate::a::plan::Plan;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn execution_failures_are_outcomes_in_deviation_and_errors_in_probes() {
    let fx = fixtureGpuMeasurer();
    *fx.launcher.fail.lock().unwrap() = Some("boom".to_string());
    match fx.gpu.deviation(&comboGpu("2")).unwrap() {
        DeviationOutcome::Incompatible { validity } => {
            assert_eq!(validity.kind, ValidityKind::ExecutionFailed);
            assert!(validity.text.contains("boom"));
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(
        matches!(fx.gpu.time_probe(& comboGpu("2")),
        Err(MeasureError::Gpu(GpuKernelError::Launch { .. })))
    );
    *fx.launcher.fail.lock().unwrap() = None;
    *fx.rigGpu.fail_params.lock().unwrap() = Some("no params".to_string());
    assert_eq!(
        fx.gpu.time_probe(& comboGpu("2")), Err(MeasureError::Rig("no params".to_string()))
    );
    assert!(! fx.warmed());
    assert!(fx.plans().is_empty());
}
