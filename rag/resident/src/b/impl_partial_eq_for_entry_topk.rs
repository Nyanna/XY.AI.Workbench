use crate::a::entry_topk::EntryTopk;
use std::cmp::Ord;
use std::cmp::Ordering::Equal;
use std::cmp::PartialEq;

impl PartialEq for EntryTopk {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Equal
    }
}
