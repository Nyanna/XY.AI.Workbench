use crate::f::inner_staging::InnerStaging;
use crate::b::payload_staging::PayloadStaging;
use crate::a::slot_id::SlotId;
use crate::e::slot_staging::SlotStaging;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::ops::FnOnce;
use std::result::Result::Ok;
use std::result::Result;

impl StagingRing {
    pub(crate) fn with_payload<R>(
        &self,
        slot: SlotId,
        f: impl FnOnce(&mut [u8]) -> R,
    ) -> Result<R, StagingError> {
        let mut guard = self.lock();
        let s = guard.occupied_mut(slot)?;
        Ok(f(s.payload.bytes_mut()))
    }
}

#[cfg(test)]
#[path = "test/impl_staging_ring_with_payload.rs"]
mod tests;
