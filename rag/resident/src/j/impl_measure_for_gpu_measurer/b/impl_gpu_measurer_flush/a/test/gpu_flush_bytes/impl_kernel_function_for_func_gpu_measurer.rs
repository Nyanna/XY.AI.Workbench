#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::func_gpu_measurer::FuncGpuMeasurer;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for FuncGpuMeasurer {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        &self.0
    }
}
