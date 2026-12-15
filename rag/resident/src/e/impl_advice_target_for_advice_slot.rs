use crate::a::advice_advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::c::advice_slot::AdviceSlot;
use crate::b::advice_target::AdviceTarget;
use crate::a::page_range::PageRange;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;

impl AdviceTarget for AdviceSlot {
    fn advise(&self, advice: AdviceAdvice, range: PageRange) -> Result<(), AdviceError> {
        match self.current() {
            Some(target) => target.advise(advice, range),
            None => Ok(()),
        }
    }

    fn len(&self) -> u64 {
        self.current().map_or(u64::MAX, |t| t.len())
    }
}
