use crate::a::advice_advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::f::inner_index::InnerIndex;
use crate::a::page_range::PageRange;
use crate::c::advise::advise::advise;
use log::warn;
use std::convert::AsRef;
use std::option::Option::Some;
use std::result::Result::Err;
use std::time::Instant;

impl InnerIndex {
    pub(crate) fn hint(&self, offset: u64, len: u64, advice: AdviceAdvice) {
        let Some(target) = &self.advisor else {
            return;
        };
        if len == 0 {
            return;
        }
        let range = PageRange {
            start: offset,
            end: offset.saturating_add(len),
        };
        if let Err(err) = advise(target.as_ref(), advice, range) {
            warn!("memory advice {advice:?} for [{offset}, +{len}) failed: {err}");
        }
        self.tracked().insert((offset, len), Instant::now());
    }
}
