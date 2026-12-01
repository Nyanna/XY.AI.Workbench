use crate::a::advice_error::AdviceError;
use crate::a::page_range::PageRange;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

/// Validation only: start<=end, end<=len.
pub(crate) fn check_rangePage(range: PageRange, len: u64) -> Result<(), AdviceError> {
    if range.start > range.end {
        return Err(AdviceError::StartAfterEnd {
            start: range.start,
            end: range.end,
        });
    }
    if range.end > len {
        return Err(AdviceError::EndBeyondLen {
            end: range.end,
            len,
        });
    }
    Ok(())
}
