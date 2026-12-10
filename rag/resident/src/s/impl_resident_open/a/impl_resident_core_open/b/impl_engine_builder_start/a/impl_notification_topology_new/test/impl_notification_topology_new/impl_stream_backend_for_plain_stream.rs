use crate::a::gpu_event_backend::GpuEventBackend;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::plain_stream::PlainStream;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl StreamBackend for PlainStream {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        Err("unused".to_string())
    }
}
