use crate::a::slot_id::SlotId;
use crate::h::slot_lease::SlotLease;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use log::warn;
use std::ops::Drop;
use std::result::Result::Err;

impl Drop for SlotLease<'_> {
    fn drop(&mut self) {
        if self.armed {
            if let Err(e) = self.ring.release(self.slot) {
                warn!("staging slot {:?} could not be released: {e}", self.slot);
            }
        }
    }
}
