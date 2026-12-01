use crate::a::kernel_function::KernelFunction;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::mock_function::MockFunction;
use std::any::Any;

impl KernelFunction for MockFunction {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        "test_entry"
    }
}
