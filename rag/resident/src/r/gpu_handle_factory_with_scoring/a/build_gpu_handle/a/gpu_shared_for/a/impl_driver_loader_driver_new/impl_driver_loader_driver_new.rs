use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::a::text_driver::textDriver;
use cudarc::driver::CudaContext;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl DriverLoaderDriver {
    /// Retains the primary context of device `ordinal`.
    pub(crate) fn new(ordinal: u32) -> Result<DriverLoaderDriver, String> {
        let ctx = catch_unwind(AssertUnwindSafe(|| CudaContext::new(ordinal as usize)))
            .map_err(|_| "CUDA driver could not be loaded".to_string())?
            .map_err(textDriver)?;
        DriverLoaderDriver::from_context(ctx)
    }
}

#[cfg(test)]
#[path = "test/impl_driver_loader_driver_new.rs"]
mod tests;
