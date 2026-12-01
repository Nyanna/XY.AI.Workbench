use crate::a::stamp_counter::StampCounter;
use std::sync::atomic::AtomicU64;

impl StampCounter {
    pub(crate) fn new() -> StampCounter {
        StampCounter {
            last: AtomicU64::new(0),
        }
    }
}
