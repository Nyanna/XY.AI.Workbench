use crate::g::kernel_register::KernelRegister;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel::MockCompilerKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_loader_kernel::MockLoaderKernel;
use std::sync::Arc;

pub(crate) struct FixtureKernel {
    pub(crate) reg: Arc<KernelRegister>,
    pub(crate) compiler: Arc<MockCompilerKernel>,
    pub(crate) loader: Arc<MockLoaderKernel>,
}
