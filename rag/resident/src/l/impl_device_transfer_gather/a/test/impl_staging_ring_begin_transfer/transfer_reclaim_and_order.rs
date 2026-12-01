use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::a::slot_id::SlotId;
use crate::a::slot_state::SlotState;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn transfer_reclaim_and_order() {
    let r = StagingRing::new(3, 1).unwrap();
    let a = r.acquire().unwrap();
    let b = r.acquire().unwrap();
    let (ea, ca) = Event::mock();
    let (eb, cb) = Event::mock();
    r.begin_transfer(b, eb).unwrap();
    r.begin_transfer(a, ea).unwrap();
    assert_eq!(r.in_flight_slots(), vec![b, a]);
    assert_eq!(r.in_flight_count(), 2);
    assert_eq!(r.begin_transfer(a, Event::mock().0), Err(StagingError::InvalidSlot));
    cb.complete();
    assert_eq!(r.slot_state(b), Some(SlotState::Free));
    assert_eq!(r.in_flight_slots(), vec![a]);
    ca.complete();
    assert_eq!(r.in_flight_count(), 0);
}
