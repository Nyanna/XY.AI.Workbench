use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::capturing_compiler::CapturingCompiler;
use crate::b::compile_request::CompileRequest;
use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_fn::fixtureGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use std::clone::Clone;
use std::vec::Vec;

pub(crate) fn requested_sources<const DIM: usize>() -> Vec<CompileRequest> {
    let f = fixtureGpu::<DIM>();
    let mut lane = laneGpu();
    let p = params(0, 2);
    for dtype in [DTypeD::F32, DTypeD::F16] {
        f.kernels.dense_dot(&mut lane, dtype, &p, u64::MAX).unwrap();
        f.kernels.fused_max_sim(&mut lane, dtype, &p, u64::MAX).unwrap();
    }
    let requests = f.compiler.requests.lock().unwrap().clone();
    requests
}
