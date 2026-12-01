use crate::a::entry_topk::EntryTopk;
use crate::a::hit_topk::HitTopk;
use crate::b::top_k::TopK;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

impl TopK {
    /// Best hit first.
    pub(crate) fn into_sorted_vec(self) -> Vec<HitTopk> {
        self.heap
            .into_sorted_vec()
            .into_iter()
            .map(|e| HitTopk {
                offset: e.offset,
                score: e.score,
            })
            .collect()
    }
}
