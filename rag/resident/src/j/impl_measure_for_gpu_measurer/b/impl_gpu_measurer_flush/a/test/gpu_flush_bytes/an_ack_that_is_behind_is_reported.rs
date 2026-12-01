use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fx_gpu::FxGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_rig::MockRig;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use std::result::Result::Err;
use std::sync::atomic::Ordering;

#[test]
fn an_ack_that_is_behind_is_reported() {
    let fx = fixtureGpuMeasurer();
    fx.rigGpu.ack_nothing.store(true, Ordering::SeqCst);
    assert!(
        matches!(fx.gpu.time_probe(& comboGpu("2")),
        Err(MeasureError::Gpu(GpuKernelError::AckBehind { required : 1, acked : 0 })))
    );
    assert!(! fx.warmed());
    match fx.gpu.deviation(&comboGpu("2")).unwrap() {
        DeviationOutcome::Incompatible { validity } => {
            assert_eq!(validity.kind, ValidityKind::ExecutionFailed);
            assert!(validity.text.contains("not acknowledged"));
        }
        other => panic!("unexpected {other:?}"),
    }
}
