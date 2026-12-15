use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
use std::result::Result;
use std::sync::atomic::Ordering;
use crate::a::stamp_error::StampError::Exhausted;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;

impl StampCounter {
    pub(crate) fn next(&self) -> Result<Stamp, StampError> {
        self.last
            .try_update(AcqRel, Acquire, |v| v.checked_add(1))
            .map(|prev| Stamp(prev + 1))
            .map_err(|_| Exhausted)
    }
}

#[cfg(test)]
#[path = "test/impl_stamp_counter_next.rs"]
mod tests;
