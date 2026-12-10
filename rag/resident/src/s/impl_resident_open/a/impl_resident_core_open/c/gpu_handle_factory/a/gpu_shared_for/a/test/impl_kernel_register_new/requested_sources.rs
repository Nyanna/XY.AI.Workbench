#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::capturing_compiler::CapturingCompiler;
use crate::b::compile_request::CompileRequest;
use crate::a::d_type::DType;
use crate::d::event::Event;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_fn::fixtureGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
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
