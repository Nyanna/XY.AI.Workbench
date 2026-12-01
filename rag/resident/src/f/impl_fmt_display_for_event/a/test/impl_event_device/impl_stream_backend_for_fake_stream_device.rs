#[cfg(test)]
use crate::f::impl_fmt_display_for_event::a::impl_event_device::tests::fake_gpu_event::FakeGpuEvent;
#[cfg(test)]
use crate::f::impl_fmt_display_for_event::a::impl_event_device::tests::fake_stream_device::FakeStreamDevice;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

impl StreamBackend for FakeStreamDevice {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        if self.fail {
            return Err("no record".into());
        }
        Ok(
            Box::new(FakeGpuEvent {
                ready: AtomicBool::new(true),
                fail: AtomicBool::new(false),
                queries: Arc::new(AtomicUsize::new(0)),
            }),
        )
    }
}
