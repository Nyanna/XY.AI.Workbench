use crate::a::device_handle::DeviceHandle;
use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::c::gap::Gap;
use crate::c::mock_event_control::MockEventControl;
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;
use std::string::ToString;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Release;

#[test]
fn wait_failure_does_not_touch_cells() {
    let (mut db, c, a) = setupDoorbell();
    c.test_store(2, Release);
    let (event, ctl) = Event::mock();
    ctl.fail("x");
    let err = db.wait(&event).err().unwrap();
    assert_eq!(
        err, DoorbellError::Event(EventError { device : DeviceHandle::CpuHandle, cause : "x"
        .to_string() })
    );
    assert_eq!(c.test_load(Ordering::Acquire), 2);
    assert_eq!(a.test_load(Ordering::Acquire), 0);
}
