use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::string::String;
use std::string::ToString;
use cudarc::driver::result::DriverError;

pub(crate) fn textGpuKernel(e: DriverError) -> String {
        e.to_string()
    }
