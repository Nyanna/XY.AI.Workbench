use crate::g::kernel_register::KernelRegister;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::mock_compiler_kernel::MockCompilerKernel;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::mock_loader_kernel::MockLoaderKernel;
use std::sync::Arc;

pub(crate) struct FixtureKernel {
    pub(crate) reg: Arc<KernelRegister>,
    pub(crate) compiler: Arc<MockCompilerKernel>,
    pub(crate) loader: Arc<MockLoaderKernel>,
}
