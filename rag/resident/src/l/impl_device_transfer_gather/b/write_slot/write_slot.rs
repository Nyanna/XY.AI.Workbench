use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::ops::IndexMut;
use std::result::Result;

/// Zero-fills `[from, to)` of the slot payload and stores `bytes` at `to`.
pub(crate) fn write_slot(
    ring: &StagingRing,
    slot: SlotId,
    from: u64,
    to: u64,
    bytes: &[u8],
) -> Result<(), StagingError> {
    ring.with_payload(
        slot,
        |payload| {
            let (from, to) = (from as usize, to as usize);
            payload[from..to].fill(0);
            payload[to..to + bytes.len()].copy_from_slice(bytes);
        },
    )
}
