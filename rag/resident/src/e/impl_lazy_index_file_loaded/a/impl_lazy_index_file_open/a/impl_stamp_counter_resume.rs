use crate::a::stamp_counter::StampCounter;
use std::cmp::Ord;
use std::option::Option;
use std::sync::atomic::AtomicU64;

impl StampCounter {
    /// Continues above `max(stored_max, highest_present)`.
    pub(crate) fn resume(
        stored_max: Option<u64>,
        highest_present: Option<u64>,
    ) -> StampCounter {
        let base = stored_max.unwrap_or(0).max(highest_present.unwrap_or(0));
        StampCounter {
            last: AtomicU64::new(base),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_stamp_counter_resume.rs"]
mod tests;
