use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use std::option::Option;

impl StampCounter {
    pub(crate) fn max(&self) -> Option<Stamp> {
        self.max_raw().map(Stamp)
    }
}

#[cfg(test)]
#[path = "test/impl_stamp_counter_max.rs"]
mod tests;
