use crate::a::slot_id::SlotId;
use crate::h::slot_lease::SlotLease;
use crate::a::slot_state::SlotState;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::mem::drop;
use std::option::Option::Some;

#[test]
fn lease_releases_slot_unless_handed_over() {
    let ring = StagingRing::new(2, 16).unwrap();
    let slot = ring.acquire().unwrap();
    drop(SlotLease {
        ring: &ring,
        slot,
        armed: true,
    });
    assert_eq!(ring.slot_state(slot), Some(crate::a::slot_state::SlotState::Free));
    let slot = ring.acquire().unwrap();
    let mut lease = SlotLease {
        ring: &ring,
        slot,
        armed: true,
    };
    lease.hand_over();
    drop(lease);
    assert_eq!(ring.slot_state(slot), Some(crate::a::slot_state::SlotState::Occupied));
}
