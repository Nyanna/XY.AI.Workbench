use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::event_error::EventError;
#[cfg(test)]
use crate::f::impl_fmt_display_for_event::a::impl_event_device::tests::fake_gpu_event::FakeGpuEvent;
use std::boxed::Box;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

#[test]
fn gpu_event_errors_not_cached() {
    let backend = FakeGpuEvent {
        ready: AtomicBool::new(true),
        fail: AtomicBool::new(true),
        queries: Arc::new(AtomicUsize::new(0)),
    };
    let ev = Event::gpu(0, Box::new(backend));
    let err = ev.is_complete().unwrap_err();
    assert_eq!(err.device, DeviceHandle::Gpu(0));
    assert_eq!(err.cause, "boom");
    assert_eq!(ev.to_string(), "Event(gpu:0, failed: boom)");
    assert_eq!(ev.wait().unwrap_err().cause, "sync boom");
    assert!(ev.is_complete().is_err());
}
