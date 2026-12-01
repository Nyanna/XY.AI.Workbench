use crate::a::entry_topk::EntryTopk;
use crate::b::top_k::TopK;

impl TopK {
    pub(crate) fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }
}
