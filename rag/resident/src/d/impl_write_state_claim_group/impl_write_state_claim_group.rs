use crate::a::claim_error_write::ClaimErrorWrite;
use crate::d::impl_write_state_claim_group::a::invalid_offset::INVALID_OFFSET;
use crate::a::write_state::WriteState;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use crate::a::claim_error_write::ClaimErrorWrite::LengthMismatch;
use std::sync::atomic::Ordering::AcqRel;

impl WriteState {
    /// One pointer update for the whole group; a failed member fails all later ones.
    pub(crate) fn claim_group(&self, lens: &[u64], out: &mut [u64]) -> Result<(), ClaimErrorWrite> {
        if lens.len() != out.len() {
            return Err(LengthMismatch {
                lens: lens.len(),
                out: out.len(),
            });
        }
        if lens.is_empty() {
            return Ok(());
        }
        let total = lens.iter().fold(0u64, |sum, &len| sum.saturating_add(len));
        let mut pos = self.ptr.fetch_add(total, AcqRel);
        let mut failed = false;
        for (&len, slot) in lens.iter().zip(out.iter_mut()) {
            if !failed {
                match pos.checked_add(len) {
                    Some(end) if end <= self.capacity => {
                        *slot = pos;
                        pos = end;
                        continue;
                    }
                    _ => {
                        failed = true;
                        self.record_overflow(pos, len);
                    }
                }
            }
            *slot = INVALID_OFFSET;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "test/impl_write_state_claim_group.rs"]
mod tests;
