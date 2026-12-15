use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::a::slot_id::SlotId;
use crate::a::slot_state::SlotState;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use crate::a::transfer_direction::TransferDirection;
use crate::c::transfer_error::TransferError;
use std::option::Option::Some;
use std::result::Result::Err;
use crate::d::staging_error::StagingError::Transfer;

#[test]
fn failed_event_reports_transfer_error() {
    let r = StagingRing::new(1, 1).unwrap();
    let s = r.acquire().unwrap();
    let (e, c) = Event::mock();
    r.begin_transfer(s, e).unwrap();
    c.fail("boom");
    match r.acquire() {
        Err(Transfer(t)) => assert_eq!(t.direction, TransferDirection::H2D),
        other => panic!("unexpected {:?}", other),
    }
    assert_eq!(r.slot_state(s), Some(SlotState::InFlight));
}
