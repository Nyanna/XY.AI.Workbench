use crate::a::gpu_event_backend::GpuEventBackend;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::mock_event_gpu::MockEventGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::mock_stream_gpu::MockStreamGpu;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl StreamBackend for MockStreamGpu {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        Ok(Box::new(MockEventGpu))
    }
}
