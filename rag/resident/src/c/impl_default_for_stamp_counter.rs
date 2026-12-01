use crate::a::stamp_counter::StampCounter;
use std::default::Default;

impl Default for StampCounter {
    fn default() -> Self {
        StampCounter::new()
    }
}
