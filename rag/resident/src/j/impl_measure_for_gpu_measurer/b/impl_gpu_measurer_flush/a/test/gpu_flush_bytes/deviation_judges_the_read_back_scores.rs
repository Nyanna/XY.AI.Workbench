use crate::d::bench_error::BenchError;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_rig::MockRig;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::c::workload::Workload;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn deviation_judges_the_read_back_scores() {
    let fx = fixtureGpuMeasurer();
    let mut reversed = fx.rigGpu.reference.reference_scores(2).unwrap();
    reversed.reverse();
    *fx.rigGpu.scores.lock().unwrap() = Some(Ok(reversed));
    match fx.gpu.deviation(&comboGpu("2")).unwrap() {
        DeviationOutcome::Incompatible { validity } => {
            assert_eq!(validity.kind, ValidityKind::ExceedsMax);
        }
        other => panic!("unexpected {other:?}"),
    }
    *fx.rigGpu.scores.lock().unwrap() = Some(Ok(vec![1.0; 3]));
    match fx.gpu.deviation(&comboGpu("2")).unwrap() {
        DeviationOutcome::Incompatible { validity } => {
            assert_eq!(validity.kind, ValidityKind::Degenerate);
        }
        other => panic!("unexpected {other:?}"),
    }
    *fx.rigGpu.scores.lock().unwrap() = Some(Err("device lost".to_string()));
    match fx.gpu.deviation(&comboGpu("2")).unwrap() {
        DeviationOutcome::Incompatible { validity } => {
            assert_eq!(validity.kind, ValidityKind::ExecutionFailed);
            assert_eq!(validity.text, "device lost");
        }
        other => panic!("unexpected {other:?}"),
    }
}
