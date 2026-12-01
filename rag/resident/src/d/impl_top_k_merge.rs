use crate::a::entry_topk::EntryTopk;
use crate::b::top_k::TopK;

impl TopK {
    /// Takes all hits of `other`; `k` of `self` is kept.
    pub(crate) fn merge(&mut self, other: TopK) {
        for e in other.heap {
            self.push(e.offset, e.score);
        }
    }
}
