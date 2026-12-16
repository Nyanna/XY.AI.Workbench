use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
use crate::a::plan::Plan;
use crate::a::time_probe::TimeProbe;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn a_failed_calibration_leaves_no_plan() {
    let fx = fixtureGpuMeasurer();
    fx.gpu.deviation(&comboGpu("2")).unwrap();
    *fx.launcher.fail.lock().unwrap() = Some("boom".to_string());
    assert!(matches!(fx.gpu.time_probe(& comboGpu("2")), Err(MeasureError::Gpu(_))));
    assert!(fx.plans().is_empty());
}
