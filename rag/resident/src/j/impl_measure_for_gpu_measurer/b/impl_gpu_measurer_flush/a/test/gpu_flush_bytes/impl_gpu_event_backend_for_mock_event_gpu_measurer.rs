use crate::a::gpu_event_backend::GpuEventBackend;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_event_gpu_measurer::MockEventGpuMeasurer;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl GpuEventBackend for MockEventGpuMeasurer {
    fn query(&self) -> Result<bool, String> {
        Ok(true)
    }

    fn synchronize(&self) -> Result<(), String> {
        Ok(())
    }
}
