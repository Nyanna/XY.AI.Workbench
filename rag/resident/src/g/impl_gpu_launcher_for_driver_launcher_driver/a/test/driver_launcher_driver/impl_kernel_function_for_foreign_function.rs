#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::foreign_function::ForeignFunction;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for ForeignFunction {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        "foreign"
    }
}
