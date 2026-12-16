use cudarc::driver::result::DriverError;
use cudarc::driver::result;
use std::string::String;
use std::string::ToString;

pub(crate) fn textGpuKernel(e: DriverError) -> String {
        e.to_string()
    }
