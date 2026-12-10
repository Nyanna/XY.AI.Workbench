#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::buffer::Buffer;
use crate::e::cuda_backend::CudaBackend;
use crate::a::kernel_function::KernelFunction;
use crate::e::lane::Lane;
use cudarc::driver::CudaContext;
use std::sync::Arc;

pub(crate) struct RigDriver {
    pub(crate) _backend: CudaBackend,
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) lane: Lane,
    pub(crate) function: Arc<dyn KernelFunction>,
    pub(crate) buffer: Buffer,
}
