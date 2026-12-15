use crate::b::driver_function_driver::DriverFunctionDriver;
use cudarc::driver::sys;
use cudarc::driver::sys::CUfunction;

impl DriverFunctionDriver {
    pub(crate) fn raw(&self) -> CUfunction {
        self.raw
    }
}
