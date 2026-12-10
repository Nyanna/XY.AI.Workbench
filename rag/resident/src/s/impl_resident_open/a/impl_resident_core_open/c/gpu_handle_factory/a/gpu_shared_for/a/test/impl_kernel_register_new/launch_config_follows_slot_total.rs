#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::call_gpu::CallGpu;
use crate::a::d_type::DType;
use crate::d::event::Event;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu::MockLauncherGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_fn::fixtureGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;

#[test]
fn launch_config_follows_slot_total() {
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    let mut acked = 0;
    for (head, tail, grid) in [(0u32, 0u32, 1u32), (0, 1, 1), (3, 8, 5), (10, 10, 1)] {
        f.kernels
            .fused_max_sim(&mut lane, DType::F32, &params(head, tail), acked)
            .unwrap();
        acked += 1;
        let calls = f.launcher.calls.lock().unwrap();
        let cfg = &calls.last().unwrap().cfg;
        assert_eq!(cfg.grid, grid);
        assert_eq!(cfg.block, 128);
        assert_eq!(cfg.dynamic_shared, 0);
    }
}
