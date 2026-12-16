use crate::a::kernel_function::KernelFunction;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::stub_function::StubFunction;
use std::any::Any;

impl KernelFunction for StubFunction {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        "stub"
    }
}
