#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::driver_function_gpu::DriverFunctionGpu;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for DriverFunctionGpu {
    fn as_any(&self) -> &dyn Any {
            self
        }

    fn symbol(&self) -> &str {
            &self.symbol
        }
}
