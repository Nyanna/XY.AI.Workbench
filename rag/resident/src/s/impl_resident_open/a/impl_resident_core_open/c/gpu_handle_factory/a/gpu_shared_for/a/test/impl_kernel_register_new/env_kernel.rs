use crate::g::kernel_register::KernelRegister;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel_scoring::MockCompilerKernelScoring;
use std::sync::Arc;

pub(crate) struct EnvKernel {
    pub(crate) register: Arc<KernelRegister>,
    pub(crate) compiler: Arc<MockCompilerKernelScoring>,
}
