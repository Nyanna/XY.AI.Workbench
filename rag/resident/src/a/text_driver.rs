use cudarc::driver::result::DriverError;
use cudarc::driver::result;
use std::string::String;
use std::string::ToString;

pub(crate) fn textDriver(e: DriverError) -> String {
    e.to_string()
}
