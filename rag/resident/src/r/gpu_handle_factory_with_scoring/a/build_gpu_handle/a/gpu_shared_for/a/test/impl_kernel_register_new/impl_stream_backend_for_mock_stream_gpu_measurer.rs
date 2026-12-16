use crate::a::gpu_event_backend::GpuEventBackend;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_event_gpu_measurer::MockEventGpuMeasurer;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_stream_gpu_measurer::MockStreamGpuMeasurer;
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
