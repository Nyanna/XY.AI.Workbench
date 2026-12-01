use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::d::event::Event;
use crate::c::gap::Gap;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;

#[test]
fn wait_with_completed_event_and_no_gap() {
    let (mut db, _c, _a) = setupDoorbell();
    let (event, ctl) = Event::mock();
    ctl.complete();
    assert!(db.wait(& event).unwrap().is_none());
}
