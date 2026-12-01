#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::call_gpu::CallGpu;
use crate::a::d_type::DType;
use crate::d::event::Event;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::mock_launcher_gpu::MockLauncherGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::fixture_gpu_fn::fixtureGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::lane_gpu::laneGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::params::params;
use std::ops::Index;

#[test]
fn counters_wrap() {
    let p = params(u32::MAX - 1, 2);
    assert_eq!(p.slot_total(), 4);
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    f.kernels.dense_dot(&mut lane, DType::F32, &p, 0).unwrap();
    assert_eq!(f.launcher.calls.lock().unwrap() [0].cfg.grid, 4);
}
