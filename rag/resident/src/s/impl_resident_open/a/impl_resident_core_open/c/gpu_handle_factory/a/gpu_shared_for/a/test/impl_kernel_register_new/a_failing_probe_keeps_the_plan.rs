use crate::c::combination::Combination;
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
fn a_failing_probe_keeps_the_plan() {
    let fx = fixtureGpuMeasurer();
    fx.gpu.time_probe(&comboGpu("2")).unwrap();
    let plans = fx.plans();
    *fx.rigGpu.fail_flush.lock().unwrap() = Some("flush failed".to_string());
    assert_eq!(
        fx.gpu.time_probe(& comboGpu("2")), Err(MeasureError::Rig("flush failed"
        .to_string()))
    );
    *fx.rigGpu.fail_flush.lock().unwrap() = None;
    *fx.launcher.fail.lock().unwrap() = Some("boom".to_string());
    assert!(matches!(fx.gpu.time_probe(& comboGpu("2")), Err(MeasureError::Gpu(_))));
    assert_eq!(fx.plans(), plans);
    *fx.launcher.fail.lock().unwrap() = None;
    assert!(matches!(fx.gpu.time_probe(& comboGpu("2")).unwrap(), TimeProbe::Time(_)));
}
