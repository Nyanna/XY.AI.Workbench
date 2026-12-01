use crate::a::entry_topk::EntryTopk;
use crate::b::top_k::TopK;
use std::cmp::PartialOrd;
use std::ops::Deref;
use std::ops::DerefMut;
use std::option::Option::Some;

impl TopK {
    /// Returns true if the hit was kept, including by displacing the worst one.
    pub(crate) fn push(&mut self, offset: u64, score: f32) -> bool {
        if self.k == 0 || score.is_nan() {
            return false;
        }
        let candidate = EntryTopk { offset, score };
        if self.heap.len() < self.k {
            self.heap.push(candidate);
            return true;
        }
        match self.heap.peek_mut() {
            Some(mut worst) if candidate < *worst => {
                *worst = candidate;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_top_k_push.rs"]
mod tests;
