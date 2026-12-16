use crate::a::advice_advice::AdviceAdvice::WillNeed;
use crate::a::advice_advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
use crate::a::blocking_error::BlockingError;
use crate::a::page_range::PageRange;
use crate::c::advise::advise::advise;
use crate::b::read_blocking::read_blocking;
use std::convert::AsRef;
use std::marker::Send;
use std::ops::FnOnce;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result;
use std::sync::Arc;
use tracing::warn;

/// Advises first, then reads in the blocking pool.
/// `advice: None` means `Advice::WillNeed`; `source: None` means no hint.
pub(crate) async fn read_with_advice<T, F>(
    source: Option<Arc<dyn AdviceTarget>>,
    range: PageRange,
    advice: Option<AdviceAdvice>,
    f: F,
) -> Result<T, BlockingError>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    if let Some(target) = source {
        let advice = advice.unwrap_or(WillNeed);
        if let Err(err) = advise(target.as_ref(), advice, range) {
            warn!(? advice, ? range, % err, "advice rejected");
        }
    }
    read_blocking(f).await
}
