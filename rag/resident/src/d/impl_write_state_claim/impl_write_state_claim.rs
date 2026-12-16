use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::a::write_state::WriteState;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

impl WriteState {
    pub(crate) fn claim(&self, len: u64) -> ClaimWrite {
        let old = self.ptr.fetch_add(len, Ordering::AcqRel);
        match old.checked_add(len) {
            Some(end) if end <= self.capacity => ClaimWrite::Ok { offset: old },
            _ => {
                self.record_overflow(old, len);
                ClaimWrite::Invalid
            }
        }
    }
}

#[cfg(test)]
#[path = "test/impl_write_state_claim.rs"]
mod tests;
