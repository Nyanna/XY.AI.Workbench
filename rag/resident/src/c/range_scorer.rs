use crate::b::top_k::TopK;
use std::clone::Clone;
use std::vec::Vec;

/// Top-k per query of a batch, accumulated over several slot ranges.
#[derive(Debug, Clone)]
pub(crate) struct RangeScorer {
    pub(crate) tops: Vec<TopK>,
    pub(crate) k: usize,
}
