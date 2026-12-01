#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::capturing_compiler::CapturingCompiler;
use crate::b::compile_request::CompileRequest;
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
use std::clone::Clone;
use std::vec::Vec;

pub(crate) fn requested_sources<const DIM: usize>() -> Vec<CompileRequest> {
    let f = fixtureGpu::<DIM>();
    let mut lane = laneGpu();
    let p = params(0, 2);
    for dtype in [DType::F32, DType::F16] {
        f.kernels.dense_dot(&mut lane, dtype, &p, u64::MAX).unwrap();
        f.kernels.fused_max_sim(&mut lane, dtype, &p, u64::MAX).unwrap();
    }
    let requests = f.compiler.requests.lock().unwrap().clone();
    requests
}
