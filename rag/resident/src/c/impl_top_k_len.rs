use crate::a::entry_topk::EntryTopk;
use crate::b::top_k::TopK;

impl TopK {
    pub(crate) fn len(&self) -> usize {
        self.heap.len()
    }
}
