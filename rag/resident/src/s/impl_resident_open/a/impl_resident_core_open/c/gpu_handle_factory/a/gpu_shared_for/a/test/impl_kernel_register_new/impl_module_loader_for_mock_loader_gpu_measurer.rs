use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::func_gpu_measurer::FuncGpuMeasurer;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_loader_gpu_measurer::MockLoaderGpuMeasurer;
use crate::c::module_loader::ModuleLoader;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;

impl ModuleLoader for MockLoaderGpuMeasurer {
    fn device_capability(&self) -> Option<ComputeCapability> {
        Some(ComputeCapability::new(7, 5))
    }

    fn load(
        &self,
        _image: &CodeImage,
        symbol: &str,
    ) -> Result<Arc<dyn KernelFunction>, LoadFailure> {
        Ok(Arc::new(FuncGpuMeasurer(symbol.to_string())))
    }
}
