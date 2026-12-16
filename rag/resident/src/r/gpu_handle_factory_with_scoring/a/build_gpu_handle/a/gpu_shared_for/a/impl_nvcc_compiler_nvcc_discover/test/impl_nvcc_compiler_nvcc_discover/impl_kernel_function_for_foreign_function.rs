use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::foreign_function::ForeignFunction;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for ForeignFunction {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        "foreign"
    }
}
