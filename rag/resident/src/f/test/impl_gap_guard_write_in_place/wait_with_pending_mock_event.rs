use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::d::event::Event;
use crate::c::gap::Gap;
use crate::c::mock_event_control::MockEventControl;
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use std::sync::atomic::Ordering::Release;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn wait_with_pending_mock_event() {
    let (mut db, c, _a) = setupDoorbell();
    let (event, ctl) = Event::mock();
    let t = spawn(move || {
        sleep(Duration::from_millis(30));
        c.test_store(1, Release);
        ctl.complete();
    });
    let gap = db.wait(&event).unwrap().unwrap();
    assert_eq!(gap.last(), 1);
    gap.close();
    t.join().unwrap();
}
