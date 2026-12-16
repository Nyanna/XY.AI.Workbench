use crate::c::combination::Combination;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::warmup_launches::WARMUP_LAUNCHES;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use crate::c::deviation_outcome::DeviationOutcome::Measured;

#[test]
fn deviation_of_matching_scores_is_measured() {
    let fx = fixtureGpuMeasurer();
    match fx.gpu.deviation(&comboGpu("3")).unwrap() {
        Measured { deviation, validity } => {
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
