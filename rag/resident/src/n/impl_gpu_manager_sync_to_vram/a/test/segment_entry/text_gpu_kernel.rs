use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::string::String;
use std::string::ToString;

pub(crate) fn textGpuKernel(e: drv::DriverError) -> String {
        e.to_string()
    }
