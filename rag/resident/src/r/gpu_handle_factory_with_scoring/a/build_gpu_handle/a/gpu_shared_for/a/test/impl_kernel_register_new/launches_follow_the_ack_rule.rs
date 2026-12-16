use crate::c::combination::Combination;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use crate::a::time_probe::TimeProbe;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::combo_gpu::comboGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_measurer::fixtureGpuMeasurer;
use std::sync::atomic::Ordering;

#[test]
fn launches_follow_the_ack_rule() {
    let fx = fixtureGpuMeasurer();
    fx.gpu.time_probe(&comboGpu("2")).unwrap();
    assert_eq!(fx.rigGpu.acks.load(Ordering::SeqCst), fx.launches() - 1);
}
