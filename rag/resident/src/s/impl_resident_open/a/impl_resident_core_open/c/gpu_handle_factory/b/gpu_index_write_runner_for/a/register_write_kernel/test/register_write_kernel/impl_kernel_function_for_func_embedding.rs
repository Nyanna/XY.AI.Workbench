#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::func_embedding::FuncEmbedding;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for FuncEmbedding {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        &self.0
    }
}
