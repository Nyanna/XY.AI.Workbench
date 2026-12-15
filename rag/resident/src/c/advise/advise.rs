use crate::a::advice_advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
use crate::a::page_range::PageRange;
use crate::c::advise::a::check_range_page::check_rangePage;
use std::result::Result::Ok;
use std::result::Result;

/// Validates the range, then forwards it to the target.
pub(crate) fn advise(
    target: &dyn AdviceTarget,
    advice: AdviceAdvice,
    range: PageRange,
) -> Result<(), AdviceError> {
    check_rangePage(range, target.len())?;
    if range.start == range.end {
        return Ok(());
    }
    target.advise(advice, range)
}
