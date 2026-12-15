use crate::a::entry_topk::EntryTopk;
use std::cmp::Ord;
use std::cmp::Ordering;
use std::cmp::PartialEq;
use std::cmp::Ordering::Equal;

impl PartialEq for EntryTopk {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Equal
    }
}
