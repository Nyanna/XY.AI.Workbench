use crate::a::entry_topk::EntryTopk;
use std::clone::Clone;
use std::collections::BinaryHeap;

/// Bounded set of the best hits of one query.
#[derive(Debug, Clone)]
pub(crate) struct TopK {
    pub(crate) k: usize,
    pub(crate) heap: BinaryHeap<EntryTopk>,
}
