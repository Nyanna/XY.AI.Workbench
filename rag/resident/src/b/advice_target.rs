use crate::a::advice_advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::a::page_range::PageRange;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

/// Replaceable hint target. Implementations must not block for I/O.
pub(crate) trait AdviceTarget: Send + Sync {
    /// Length of the target in bytes.
    fn len(&self) -> u64;
    /// Apply advice. The range is already validated and non-empty.
    fn advise(&self, advice: AdviceAdvice, range: PageRange) -> Result<(), AdviceError>;
}
