use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::c::mock_event_control::MockEventControl;
use std::clone::Clone;
use std::result::Result::Ok;
use std::string::ToString;
use std::thread;
use std::time::Duration;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn mock_event_lifecycle() {
    let (ev, ctl) = Event::mock();
    assert_eq!(ev.is_complete(), Ok(false));
    let clone = ev.clone();
    let h = spawn(move || clone.wait());
    sleep(Duration::from_millis(20));
    ctl.complete();
    assert_eq!(h.join().unwrap(), Ok(()));
    assert_eq!(ev.is_complete(), Ok(true));
    ctl.reset();
    assert_eq!(ev.is_complete(), Ok(false));
    ctl.fail("bad");
    let err = ev.wait().unwrap_err();
    assert_eq!(err.device, DeviceHandle::CpuHandle);
    assert_eq!(err.cause, "bad");
    assert_eq!(ev.to_string(), "Event(cpu, failed: bad)");
}
