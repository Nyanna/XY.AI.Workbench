use cudarc::driver::DriverError;
use std::string::String;
use std::string::ToString;

pub(crate) fn textGpu(e: DriverError) -> String {
    e.to_string()
}
