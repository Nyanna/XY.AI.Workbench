use crate::a::kernel_function::KernelFunction;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::stub_function::StubFunction;

impl KernelFunction for StubFunction {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn symbol(&self) -> &str {
        "stub"
    }
}
