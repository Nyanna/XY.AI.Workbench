use std::cmp::Ordering::Equal;
use crate::a::entry_topk::EntryTopk;
use std::cmp::Ord;
use std::cmp::Ordering;
use std::cmp::PartialOrd;

impl Ord for EntryTopk {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .score
            .partial_cmp(&self.score)
            .unwrap_or(Equal)
            .then(self.offset.cmp(&other.offset))
    }
}
