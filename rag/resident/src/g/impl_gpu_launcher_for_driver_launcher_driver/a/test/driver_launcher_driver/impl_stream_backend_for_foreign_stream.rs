#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::foreign_stream::ForeignStream;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl StreamBackend for ForeignStream {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        Err("not a real stream".to_string())
    }
}
