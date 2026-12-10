use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::d_type::DType;
use crate::c::deviation_outcome::DeviationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use crate::a::name::Name;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use std::cmp::PartialEq;
use std::iter::Iterator;

#[test]
fn precision_selects_the_document_dtype() {
    let fx = fixtureGpuMeasurer();
    let fp16 = comboGpu("2").with(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16()).unwrap();
    assert!(
        matches!(fx.gpu.deviation(& fp16).unwrap(), DeviationOutcome::Measured { .. })
    );
    assert!(fx.rigGpu.calls.lock().unwrap().iter().all(|c | c.0 == DType::F16));
    fx.rigGpu.calls.lock().unwrap().clear();
    fx.gpu
        .time_probe(&comboGpu("2").with(crate::c::operands::operands(), crate::c::fp32::fp32()).unwrap())
        .unwrap();
    assert!(fx.rigGpu.calls.lock().unwrap().iter().all(|c | c.0 == DType::F32));
}
