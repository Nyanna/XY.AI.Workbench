use crate::a::slot_id::SlotId;
use crate::g::staging_ring::StagingRing;

/// Releases an occupied slot on drop unless it was handed over to a transfer.
pub(crate) struct SlotLease<'a> {
    pub(crate) ring: &'a StagingRing,
    pub(crate) slot: SlotId,
    pub(crate) armed: bool,
}
