use crate::c::combination::Combination;
use std::vec::Vec;

impl Combination {
    pub(crate) fn with_seq_lens(mut self, lens: Vec<usize>) -> Self {
        self.seq_lens = lens;
        self
    }
}

#[cfg(test)]
#[path = "test/impl_combination_with_seq_lens.rs"]
mod tests;
