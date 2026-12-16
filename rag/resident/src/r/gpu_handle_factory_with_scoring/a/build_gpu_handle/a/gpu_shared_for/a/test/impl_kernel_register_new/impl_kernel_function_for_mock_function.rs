use crate::a::kernel_function::KernelFunction;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_function::MockFunction;
use std::any::Any;

impl KernelFunction for MockFunction {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        "test_entry"
    }
}
