use crate::a::gpu_event_backend::GpuEventBackend;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::mock_event_lane::MockEventLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::mock_stream_lane::MockStreamLane;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl StreamBackend for MockStreamLane {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        Ok(
            Box::new(MockEventLane {
                done: self.done.clone(),
                fail: self.fail.clone(),
            }),
        )
    }
}
