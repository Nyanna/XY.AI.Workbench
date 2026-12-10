use crate::a::kernel_function::KernelFunction;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::stub_function::StubFunction;

impl KernelFunction for StubFunction {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn symbol(&self) -> &str {
        "stub"
    }
}
