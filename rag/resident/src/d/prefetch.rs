use crate::a::advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
use crate::a::page_range::PageRange;
use crate::c::advise::advise::advise;
use std::result::Result;
use crate::a::advice::AdviceAdvice::WillNeed;

/// Equivalent to `advise(target, Advice::WillNeed, range)`.
pub(crate) fn prefetch(target: &dyn AdviceTarget, range: PageRange) -> Result<(), AdviceError> {
    advise(target, WillNeed, range)
}
