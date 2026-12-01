use crate::c::range_scorer::RangeScorer;
use crate::b::top_k::TopK;

impl RangeScorer {
    pub(crate) fn num_queries(&self) -> usize {
        self.tops.len()
    }
}
