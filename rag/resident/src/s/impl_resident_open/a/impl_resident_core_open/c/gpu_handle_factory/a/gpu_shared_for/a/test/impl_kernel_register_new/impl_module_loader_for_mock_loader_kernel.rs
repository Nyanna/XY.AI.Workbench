use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::func_kernel::FuncKernel;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_loader_kernel::MockLoaderKernel;
use crate::c::module_loader::ModuleLoader;
use std::ops::Fn;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl ModuleLoader for MockLoaderKernel {
    fn device_capability(&self) -> Option<ComputeCapability> {
        self.cc
    }

    fn load(
        &self,
        image: &CodeImage,
        symbol: &str,
    ) -> Result<Arc<dyn KernelFunction>, LoadFailure> {
        self.calls.fetch_add(1, SeqCst);
        (self.f)(image, symbol)?;
        Ok(Arc::new(FuncKernel(symbol.to_string())))
    }
}
