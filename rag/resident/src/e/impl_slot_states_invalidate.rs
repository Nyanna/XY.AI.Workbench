use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use std::ops::Index;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;

impl SlotStates {
    /// Tombstone: clears the valid bit and the token count; idempotent.
    pub(crate) fn invalidate(&self, slot: SlotKernel) -> Result<(), SlotError> {
        let idx = self.check(slot)?;
        self.words[idx / 64].fetch_and(!(1u64 << (idx % 64)), Ordering::AcqRel);
        self.tokens[idx].store(0, Ordering::Release);
        Ok(())
    }
}
