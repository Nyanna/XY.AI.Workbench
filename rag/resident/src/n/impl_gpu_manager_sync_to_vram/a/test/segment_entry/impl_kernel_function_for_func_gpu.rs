#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::func_gpu::FuncGpu;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for FuncGpu {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        &self.0
    }
}
