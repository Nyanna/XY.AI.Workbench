#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::func_kernel_scoring::FuncKernelScoring;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for FuncKernelScoring {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        &self.0
    }
}
