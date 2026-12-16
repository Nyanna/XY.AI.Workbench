use crate::a::batch_limit::BatchLimit::Tokens;
use crate::a::batch_limit::BatchLimit;
use crate::g::impl_batch_source_form_batch::a::fit_state::FitState;
use crate::a::padded_len::padded_len;
use std::cmp::Ord;
use std::iter::Iterator;

impl FitState {
    pub(crate) fn absorb(&mut self, limit: &BatchLimit, lens: &[usize]) {
        self.tasks += 1;
        self.rows += lens.len();
        if let Tokens { max_seq_len, .. } = limit {
            self.padded = lens
                .iter()
                .map(|&l| padded_len(l, *max_seq_len))
                .fold(self.padded, usize::max);
        }
    }
}
