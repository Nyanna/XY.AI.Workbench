#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::driver_function_gpu::DriverFunctionGpu;
use std::marker::Sync;

unsafe impl Sync for DriverFunctionGpu {}
