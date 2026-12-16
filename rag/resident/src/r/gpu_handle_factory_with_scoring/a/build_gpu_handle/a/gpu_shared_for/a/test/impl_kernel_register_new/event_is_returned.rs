use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_fn::fixtureGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;

#[test]
fn event_is_returned() {
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    let ev = f.kernels.fused_max_sim(&mut lane, DTypeD::F32, &params(0, 2), 0).unwrap();
    assert!(ev.is_complete().unwrap());
}
