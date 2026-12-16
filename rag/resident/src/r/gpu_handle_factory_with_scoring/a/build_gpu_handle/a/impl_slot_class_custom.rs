use crate::a::max_class_tokens::MAX_CLASS_TOKENS;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::c::slot_error::SlotError::InvalidClass;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl SlotClass {
    pub(crate) fn custom(max_tokens: u32) -> Result<SlotClass, SlotError> {
        if max_tokens == 0 || max_tokens > MAX_CLASS_TOKENS {
            return Err(InvalidClass {
                max_tokens,
            });
        }
        Ok(SlotClass(max_tokens))
    }
}

#[cfg(test)]
#[path = "test/impl_slot_class_custom.rs"]
mod tests;
