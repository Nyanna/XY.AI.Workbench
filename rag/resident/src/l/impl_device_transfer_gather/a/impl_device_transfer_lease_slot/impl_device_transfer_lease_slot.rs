use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::slot_id::SlotId;
use crate::h::slot_lease::SlotLease;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use crate::c::transfer_error::TransferError;
use crate::e::device_transfer_error::DeviceTransferError::Staging;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl DeviceTransfer {
    pub(crate) fn lease_slot(&self) -> Result<SlotLease<'_>, DeviceTransferError> {
        match self.ring.acquire_wait() {
            Ok(slot) => {
                Ok(SlotLease {
                    ring: &self.ring,
                    slot,
                    armed: true,
                })
            }
            Err(StagingError::Transfer(t)) => Err(DeviceTransferError::Transfer(t)),
            Err(e) => Err(Staging(e)),
        }
    }
}
