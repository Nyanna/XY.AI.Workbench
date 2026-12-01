use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::result::Result;
use std::sync::Arc;

pub(crate) trait ModuleLoader: Send + Sync {
    fn device_capability(&self) -> Option<ComputeCapability>;
    fn load(
        &self,
        image: &CodeImage,
        symbol: &str,
    ) -> Result<Arc<dyn KernelFunction>, LoadFailure>;
}
