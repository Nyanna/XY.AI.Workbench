use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::result::Result;

impl StagingRing {
    /// Free -> Occupied. Waits for the oldest transfer when the candidate slot is in flight;
    /// returns `Exhausted` when every slot is occupied and none is in flight.
    pub(crate) fn acquire(&self) -> Result<SlotId, StagingError> {
        self.acquire_with(false)
    }
}

#[cfg(test)]
#[path = "test/impl_staging_ring_acquire.rs"]
mod tests;
