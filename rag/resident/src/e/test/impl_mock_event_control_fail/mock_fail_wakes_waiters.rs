use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::c::mock_event_control::MockEventControl;
use std::clone::Clone;
use std::thread;
use std::time::Duration;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn mock_fail_wakes_waiters() {
    let (ev, ctl) = Event::mock();
    let e = ev.clone();
    let h = spawn(move || e.wait());
    sleep(Duration::from_millis(20));
    ctl.fail("late");
    assert_eq!(h.join().unwrap().unwrap_err().cause, "late");
}
