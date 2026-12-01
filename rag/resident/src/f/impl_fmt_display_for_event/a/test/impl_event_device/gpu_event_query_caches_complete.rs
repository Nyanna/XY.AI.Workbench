use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::event_error::EventError;
#[cfg(test)]
use crate::f::impl_fmt_display_for_event::a::impl_event_device::tests::fake_gpu_event::FakeGpuEvent;
use std::boxed::Box;
use std::clone::Clone;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn gpu_event_query_caches_complete() {
    let queries = Arc::new(AtomicUsize::new(0));
    let backend = FakeGpuEvent {
        ready: AtomicBool::new(true),
        fail: AtomicBool::new(false),
        queries: queries.clone(),
    };
    let ev = Event::gpu(1, Box::new(backend));
    assert_eq!(ev.device(), DeviceHandle::Gpu(1));
    assert_eq!(ev.is_complete(), Ok(true));
    assert_eq!(ev.is_complete(), Ok(true));
    assert_eq!(queries.load(Ordering::SeqCst), 1);
    assert_eq!(ev.to_string(), "Event(gpu:1, complete)");
}
