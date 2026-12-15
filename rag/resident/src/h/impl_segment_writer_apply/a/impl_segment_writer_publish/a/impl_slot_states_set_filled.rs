use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use crate::c::slot_error::SlotError::TokensExceedClass;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::Release;

impl SlotStates {
    pub(crate) fn set_filled(&self, slot: SlotKernel, tokens: u32) -> Result<(), SlotError> {
        let idx = self.check(slot)?;
        if tokens > self.max_tokens {
            return Err(TokensExceedClass {
                tokens,
                max: self.max_tokens,
            });
        }
        self.tokens[idx].store(tokens, Relaxed);
        self.words[idx / 64].fetch_or(1u64 << (idx % 64), Release);
        Ok(())
    }
}
