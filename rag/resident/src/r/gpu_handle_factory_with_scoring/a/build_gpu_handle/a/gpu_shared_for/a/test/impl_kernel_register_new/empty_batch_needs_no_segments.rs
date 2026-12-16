use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::call_gpu::CallGpu;
use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu::MockLauncherGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_fn::fixtureGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use std::ops::Index;

#[test]
fn empty_batch_needs_no_segments() {
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    let p = KernelParams {
        segment_count: 0,
        ..params(4, 4)
    };
    f.kernels.dense_dot(&mut lane, DTypeD::F32, &p, 0).unwrap();
    assert_eq!(f.launcher.calls.lock().unwrap() [0].cfg.grid, 1);
}
