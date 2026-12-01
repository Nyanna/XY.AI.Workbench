use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::warmup_launches::WARMUP_LAUNCHES;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fixture_gpu_measurer::fixtureGpuMeasurer;

#[test]
fn deviation_of_matching_scores_is_measured() {
    let fx = fixtureGpuMeasurer();
    match fx.gpu.deviation(&comboGpu("3")).unwrap() {
        DeviationOutcome::Measured { deviation, validity } => {
            assert_eq!(deviation, 0.0);
            assert_eq!(validity.kind, ValidityKind::Valid);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(fx.launches(), WARMUP_LAUNCHES + 1);
    assert!(fx.warmed());
    fx.gpu.deviation(&comboGpu("3")).unwrap();
    assert_eq!(fx.launches(), WARMUP_LAUNCHES + 2);
    assert_eq!(fx.flushes(), 0);
}
