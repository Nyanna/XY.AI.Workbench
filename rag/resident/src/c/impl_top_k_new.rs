use crate::a::entry_topk::EntryTopk;
use crate::b::top_k::TopK;
use std::collections::BinaryHeap;

impl TopK {
    pub(crate) fn new(k: usize) -> TopK {
        TopK {
            k,
            heap: BinaryHeap::new(),
        }
    }
}
