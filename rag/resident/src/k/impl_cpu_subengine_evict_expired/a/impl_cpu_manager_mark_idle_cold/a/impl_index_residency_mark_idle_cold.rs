use crate::a::advice::Advice;
use crate::a::advice_error::AdviceError;
use crate::g::index_residency::IndexResidency;
use crate::f::inner_index::InnerIndex;
use crate::a::page_range::PageRange;
use crate::a::span::Span;
use crate::c::advise::advise::advise;
use log::warn;
use std::cmp::PartialOrd;
use std::convert::AsRef;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::time::Instant;
use std::vec::Vec;

impl IndexResidency {
    /// Marks tracked ranges idle for at least `idle_after` as cold and stops tracking them.
    pub(crate) fn mark_idle_cold(&self, now: Instant) -> usize {
        let Some(advisor) = &self.inner.advisor else {
            return 0;
        };
        let idle: Vec<Span> = {
            let mut tracked = self.inner.tracked();
            let idle: Vec<Span> = tracked
                .iter()
                .filter(|(_, used)| {
                    now.saturating_duration_since(**used) >= self.inner.idle_after
                })
                .map(|(span, _)| *span)
                .collect();
            for span in &idle {
                tracked.remove(span);
            }
            idle
        };
        for &(offset, len) in &idle {
            let range = PageRange {
                start: offset,
                end: offset.saturating_add(len),
            };
            if let Err(err) = advise(advisor.as_ref(), Advice::Cold, range) {
                warn!("cold advice for [{offset}, +{len}) failed: {err}");
            }
        }
        idle.len()
    }
}

#[cfg(test)]
#[path = "test/impl_index_residency_mark_idle_cold.rs"]
mod tests;
