use crate::b::driver_function_driver::DriverFunctionDriver;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for DriverFunctionDriver {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "DriverFunction({})", self.symbol)
    }
}
