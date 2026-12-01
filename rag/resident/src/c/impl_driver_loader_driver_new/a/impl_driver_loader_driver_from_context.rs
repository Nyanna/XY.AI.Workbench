use crate::a::compute_capability::ComputeCapability;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::a::text_driver::textDriver;
use cudarc::driver::CudaContext;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl DriverLoaderDriver {
    pub(crate) fn from_context(ctx: Arc<CudaContext>) -> Result<DriverLoaderDriver, String> {
        let (major, minor) = ctx.compute_capability().map_err(textDriver)?;
        Ok(DriverLoaderDriver {
            ctx,
            capability: ComputeCapability::new(major as u32, minor as u32),
        })
    }
}
