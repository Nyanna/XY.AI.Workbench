use crate::a::entry_topk::EntryTopk;
use std::cmp::Ord;
use std::cmp::Ordering;
use std::cmp::PartialOrd;
use std::option::Option::Some;
use std::option::Option;

impl PartialOrd for EntryTopk {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
