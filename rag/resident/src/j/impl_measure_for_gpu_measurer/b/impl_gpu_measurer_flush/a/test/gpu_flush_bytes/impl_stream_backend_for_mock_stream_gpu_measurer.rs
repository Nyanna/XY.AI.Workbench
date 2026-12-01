use crate::a::gpu_event_backend::GpuEventBackend;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_event_gpu_measurer::MockEventGpuMeasurer;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_stream_gpu_measurer::MockStreamGpuMeasurer;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl StreamBackend for MockStreamGpuMeasurer {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        Ok(Box::new(MockEventGpuMeasurer))
    }
}
