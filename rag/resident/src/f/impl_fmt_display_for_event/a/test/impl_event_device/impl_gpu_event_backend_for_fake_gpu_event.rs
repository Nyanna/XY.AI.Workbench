#[cfg(test)]
use crate::f::impl_fmt_display_for_event::a::impl_event_device::tests::fake_gpu_event::FakeGpuEvent;
use crate::a::gpu_event_backend::GpuEventBackend;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;

impl GpuEventBackend for FakeGpuEvent {
    fn query(&self) -> Result<bool, String> {
        self.queries.fetch_add(1, Ordering::SeqCst);
        if self.fail.load(Ordering::SeqCst) {
            return Err("boom".into());
        }
        Ok(self.ready.load(Ordering::SeqCst))
    }

    fn synchronize(&self) -> Result<(), String> {
        if self.fail.load(Ordering::SeqCst) { Err("sync boom".into()) } else { Ok(()) }
    }
}
