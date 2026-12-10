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
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::b::value_capability::ValueCapability;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use std::result::Result::Err;

#[test]
fn incompatible_combinations_touch_no_device() {
    let fx = fixtureGpuMeasurer();
    let cases = [
        comboGpu("2").with(crate::c::scoring_fn::scoring(), ValueCapability::new("bf16")).unwrap(),
        comboGpu("2")
            .with(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16())
            .unwrap()
            .with(crate::c::operands::operands(), crate::c::fp32::fp32())
            .unwrap(),
        comboGpu("0"),
        comboGpu("7"),
        comboGpu("x"),
        comboGpu("2").with_seq_lens(vec![0]),
    ];
    for c in &cases {
        match fx.gpu.deviation(c).unwrap() {
            DeviationOutcome::Incompatible { validity } => {
                assert_eq!(validity.kind, ValidityKind::Degenerate);
                assert!(! validity.text.is_empty());
            }
            other => panic!("unexpected {other:?} for {c}"),
        }
        assert!(matches!(fx.gpu.time_probe(c), Err(MeasureError::Config(_))), "{c}");
    }
    assert_eq!(fx.launches(), 0);
    assert_eq!(fx.flushes(), 0);
    assert!(fx.rigGpu.calls.lock().unwrap().is_empty());
    assert!(! fx.warmed());
}
