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
fn ack_check_spans_both_kernels() {
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    let p = params(0, 2);
    f.kernels.dense_dot(&mut lane, DType::F32, &p, 0).unwrap();
    let err = f.kernels.fused_max_sim(&mut lane, DType::F32, &p, 0).unwrap_err();
    assert_eq!(err, GpuKernelError::AckBehind { required : 1, acked : 0 });
    f.kernels.fused_max_sim(&mut lane, DType::F16, &p, 1).unwrap();
    let calls = f.launcher.calls.lock().unwrap();
    assert_eq!(calls[1].symbol, "xy_fused_maxsim");
}
