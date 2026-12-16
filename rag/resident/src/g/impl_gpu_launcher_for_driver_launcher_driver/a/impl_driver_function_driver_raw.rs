use cudarc::driver::sys::CUfunction;
use crate::b::driver_function_driver::DriverFunctionDriver;

impl DriverFunctionDriver {
    pub(crate) fn raw(&self) -> CUfunction {
        self.raw
    }
}
