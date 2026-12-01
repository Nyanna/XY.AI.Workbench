use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::vec::Vec;

pub(crate) fn slot_bytes(ring: &StagingRing, slot: SlotId) -> Vec<u8> {
    ring.with_payload(slot, |p| p.to_vec()).unwrap()
}
