use crate::g::kernel_register::KernelRegister;
#[cfg(test)]
use crate::i::register_score_kernels::register_score_kernels::tests::mock_compiler_kernel_scoring::MockCompilerKernelScoring;
use std::sync::Arc;

pub(crate) struct EnvKernel {
    pub(crate) register: Arc<KernelRegister>,
    pub(crate) compiler: Arc<MockCompilerKernelScoring>,
}
