use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::pending_from_gpu::PendingFromGpu;
use crate::a::plan::Plan;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::combo_gpu::comboGpu;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fixture_with_gpu::fixture_withGpu;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn interruption_is_checked_before_the_first_and_between_groups() {
    let pending = Arc::new(PendingFromGpu {
        calls: AtomicUsize::new(0),
        from: 2,
    });
    let fx = fixture_withGpu(20_000.0, pending.clone());
    fx.gpu.deviation(&comboGpu("2")).unwrap();
    assert_eq!(pending.calls.load(Ordering::SeqCst), 0);
    let before = fx.launches();
    assert_eq!(fx.gpu.time_probe(& comboGpu("2")).unwrap(), TimeProbe::Interrupted);
    assert_eq!(fx.launches(), before + 1 + 5);
    assert_eq!(pending.calls.load(Ordering::SeqCst), 2);
    assert_eq!(fx.plans().len(), 1);
}
