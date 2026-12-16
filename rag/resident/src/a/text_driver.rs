use cudarc::driver::DriverError;
use std::string::String;
use std::string::ToString;

pub(crate) fn textDriver(e: DriverError) -> String {
    e.to_string()
}
