use crate::b::driver_function_driver::DriverFunctionDriver;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for DriverFunctionDriver {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        &self.symbol
    }
}
