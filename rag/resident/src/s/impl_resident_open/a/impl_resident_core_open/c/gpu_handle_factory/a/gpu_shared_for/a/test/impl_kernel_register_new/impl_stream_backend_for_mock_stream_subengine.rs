use crate::a::gpu_event_backend::GpuEventBackend;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_stream_subengine::MockStreamSubengine;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::marker::Send;
use std::ops::FnOnce;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl StreamBackend for MockStreamSubengine {
    fn notify_on_complete(&self, _f: Box<dyn FnOnce() + Send>) -> Result<bool, String> {
        Ok(false)
    }

    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        Err("mock stream".to_string())
    }
}
