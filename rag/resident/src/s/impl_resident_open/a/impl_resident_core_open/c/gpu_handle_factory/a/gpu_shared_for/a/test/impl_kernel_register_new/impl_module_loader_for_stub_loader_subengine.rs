use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_function::MockFunction;
use crate::c::module_loader::ModuleLoader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stub_loader_subengine::StubLoaderSubengine;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl ModuleLoader for StubLoaderSubengine {
    fn device_capability(&self) -> Option<ComputeCapability> {
        self.capability
    }

    fn load(
        &self,
        _image: &CodeImage,
        _symbol: &str,
    ) -> Result<Arc<dyn KernelFunction>, LoadFailure> {
        Ok(Arc::new(MockFunction))
    }
}
