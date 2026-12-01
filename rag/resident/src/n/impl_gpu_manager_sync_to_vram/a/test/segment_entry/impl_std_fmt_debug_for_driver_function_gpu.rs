#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::driver_function_gpu::DriverFunctionGpu;

impl std::fmt::Debug for DriverFunctionGpu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "DriverFunction({})", self.symbol)
        }
}
