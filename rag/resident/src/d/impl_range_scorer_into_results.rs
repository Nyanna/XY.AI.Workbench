use crate::a::hit_topk::HitTopk;
use crate::c::range_scorer::RangeScorer;
use crate::b::top_k::TopK;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

impl RangeScorer {
    /// Sorted hits per query, indexed by query index.
    pub(crate) fn into_results(self) -> Vec<Vec<HitTopk>> {
        self.tops.into_iter().map(TopK::into_sorted_vec).collect()
    }
}
