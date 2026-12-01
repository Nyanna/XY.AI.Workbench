use crate::f::inner_staging::InnerStaging;
use crate::b::payload_staging::PayloadStaging;
use crate::a::slot_id::SlotId;
use crate::e::slot_staging::SlotStaging;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::result::Result::Ok;
use std::result::Result;

impl StagingRing {
    pub(crate) fn payload_ptr(&self, slot: SlotId) -> Result<*mut u8, StagingError> {
        let mut guard = self.lock();
        let s = guard.occupied_mut(slot)?;
        Ok(s.payload.as_mut_ptr())
    }
}
