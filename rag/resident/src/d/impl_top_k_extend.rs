use crate::b::top_k::TopK;
use std::iter::IntoIterator;

impl TopK {
    pub(crate) fn extend<I: IntoIterator<Item = (u64, f32)>>(&mut self, items: I) {
        for (offset, score) in items {
            self.push(offset, score);
        }
    }
}
