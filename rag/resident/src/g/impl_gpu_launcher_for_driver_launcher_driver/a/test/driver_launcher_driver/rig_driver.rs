#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::buffer::Buffer;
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
