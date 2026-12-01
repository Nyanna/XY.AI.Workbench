use crate::a::gpu_event_backend::GpuEventBackend;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::mock_event_gpu::MockEventGpu;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl GpuEventBackend for MockEventGpu {
    fn query(&self) -> Result<bool, String> {
        Ok(true)
    }

    fn synchronize(&self) -> Result<(), String> {
        Ok(())
    }
}
