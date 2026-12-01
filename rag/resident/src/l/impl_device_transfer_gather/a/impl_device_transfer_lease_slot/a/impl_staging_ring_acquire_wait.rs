use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::result::Result;

impl StagingRing {
    /// Like `acquire`, but when every slot is occupied and none is in flight it waits until a
    /// slot is released or starts a transfer instead of returning `Exhausted`. A caller that
    /// holds slots while waiting here can deadlock itself; it is meant for callers that hold
    /// at most one slot at a time and never wait on the ring while holding it.
    pub(crate) fn acquire_wait(&self) -> Result<SlotId, StagingError> {
        self.acquire_with(true)
    }
}

#[cfg(test)]
#[path = "test/impl_staging_ring_acquire_wait.rs"]
mod tests;
