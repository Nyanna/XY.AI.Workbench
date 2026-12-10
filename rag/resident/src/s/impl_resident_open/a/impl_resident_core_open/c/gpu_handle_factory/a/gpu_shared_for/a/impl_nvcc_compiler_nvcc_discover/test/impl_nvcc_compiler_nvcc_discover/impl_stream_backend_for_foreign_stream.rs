#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::foreign_stream::ForeignStream;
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
