use crate::b::driver_function_driver::DriverFunctionDriver;
use std::fmt;

impl fmt::Debug for DriverFunctionDriver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DriverFunction({})", self.symbol)
    }
}
