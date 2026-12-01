use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
#[cfg(test)]
use crate::i::register_score_kernels::register_score_kernels::tests::func_kernel_scoring::FuncKernelScoring;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
#[cfg(test)]
use crate::i::register_score_kernels::register_score_kernels::tests::mock_loader_kernel_scoring::MockLoaderKernelScoring;
use crate::c::module_loader::ModuleLoader;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;

impl ModuleLoader for MockLoaderKernelScoring {
    fn device_capability(&self) -> Option<ComputeCapability> {
        self.cc
    }

    fn load(
        &self,
        _: &CodeImage,
        symbol: &str,
    ) -> Result<Arc<dyn KernelFunction>, LoadFailure> {
        Ok(Arc::new(FuncKernelScoring(symbol.to_string())))
    }
}
