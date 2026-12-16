use crate::c::combination::Combination;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use std::result::Result::Err;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn an_ack_that_is_behind_is_reported() {
    let fx = fixtureGpuMeasurer();
    fx.rigGpu.ack_nothing.store(true, SeqCst);
    assert!(
        matches!(fx.gpu.time_probe(& comboGpu("2")),
        Err(MeasureError::Gpu(GpuKernelError::AckBehind { required : 1, acked : 0 })))
    );
    assert!(! fx.warmed());
    match fx.gpu.deviation(&comboGpu("2")).unwrap() {
        Incompatible { validity } => {
            assert_eq!(validity.kind, ValidityKind::ExecutionFailed);
            assert!(validity.text.contains("not acknowledged"));
        }
        other => panic!("unexpected {other:?}"),
    }
}
