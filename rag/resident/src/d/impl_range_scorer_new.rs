use crate::c::range_scorer::RangeScorer;
use crate::b::top_k::TopK;
use std::iter::Iterator;

impl RangeScorer {
    pub(crate) fn new(num_queries: usize, k: usize) -> RangeScorer {
        RangeScorer {
            tops: (0..num_queries).map(|_| TopK::new(k)).collect(),
            k,
        }
    }
}
