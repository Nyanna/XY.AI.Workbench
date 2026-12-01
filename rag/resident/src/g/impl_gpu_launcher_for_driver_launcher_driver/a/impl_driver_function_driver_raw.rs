use crate::b::driver_function_driver::DriverFunctionDriver;
use cudarc::driver::sys;

impl DriverFunctionDriver {
    pub(crate) fn raw(&self) -> sys::CUfunction {
        self.raw
    }
}

#[cfg(test)]
#[path = "test/impl_driver_function_driver_raw.rs"]
mod tests;
