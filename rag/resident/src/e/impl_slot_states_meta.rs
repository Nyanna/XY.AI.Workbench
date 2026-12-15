use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_meta::SlotMeta;
use crate::a::slot_states::SlotStates;
use std::ops::Index;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Relaxed;

impl SlotStates {
    pub(crate) fn meta(&self, slot: SlotKernel) -> Result<SlotMeta, SlotError> {
        let idx = self.check(slot)?;
        let valid = self.words[idx / 64].load(Acquire) & (1u64 << (idx % 64))
            != 0;
        let tokens = if valid { self.tokens[idx].load(Relaxed) } else { 0 };
        Ok(SlotMeta { valid, tokens })
    }
}
