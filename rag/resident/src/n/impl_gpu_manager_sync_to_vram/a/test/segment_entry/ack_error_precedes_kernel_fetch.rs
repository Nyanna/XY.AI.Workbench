#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::capturing_compiler::CapturingCompiler;
use crate::a::d_type::DType;
use crate::d::event::Event;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::fixture_gpu_fn::fixtureGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::lane_gpu::laneGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::params::params;
use std::sync::atomic::Ordering;

#[test]
fn ack_error_precedes_kernel_fetch() {
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    let p = params(0, 2);
    f.kernels.dense_dot(&mut lane, DType::F32, &p, 0).unwrap();
    let before = f.compiler.calls.load(Ordering::SeqCst);
    let _ = f.kernels.dense_dot(&mut lane, DType::F16, &p, 0).unwrap_err();
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), before);
}
