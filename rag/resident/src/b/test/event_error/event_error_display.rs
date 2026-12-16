use crate::a::device_handle::DeviceHandle;
use crate::b::event_error::EventError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn event_error_display() {
    let e = EventError {
        device: DeviceHandle::Gpu(3),
        cause: "x".into(),
    };
    assert_eq!(e.to_string(), "event error on gpu:3: x");
}
