use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::stub_function::StubFunction;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::stub_loader_fixture::StubLoaderFixture;
use std::option::Option::None;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl ModuleLoader for StubLoaderFixture {
    fn device_capability(&self) -> Option<ComputeCapability> {
        None
    }

    fn load(
        &self,
        _image: &CodeImage,
        _symbol: &str,
    ) -> Result<Arc<dyn KernelFunction>, LoadFailure> {
        Ok(Arc::new(StubFunction))
    }
}
