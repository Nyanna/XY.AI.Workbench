use crate::a::stamp_counter::StampCounter;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Acquire;

impl StampCounter {
    pub(crate) fn max_raw(&self) -> Option<u64> {
        match self.last.load(Acquire) {
            0 => None,
            v => Some(v),
        }
    }
}
