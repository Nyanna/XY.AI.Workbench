use crate::g::kernel_register::KernelRegister;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel_scoring::MockCompilerKernelScoring;
use std::sync::Arc;

pub(crate) struct EnvKernel {
    pub(crate) register: Arc<KernelRegister>,
    pub(crate) compiler: Arc<MockCompilerKernelScoring>,
}
