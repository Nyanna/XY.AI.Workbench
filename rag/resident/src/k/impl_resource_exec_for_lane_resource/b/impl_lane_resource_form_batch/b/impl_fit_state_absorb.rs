use crate::a::batch_limit::BatchLimit;
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_form_batch::a::fit_state::FitState;
use crate::a::padded_len::padded_len::padded_len;
use std::cmp::Ord;
use std::iter::Iterator;

impl FitState {
    pub(crate) fn absorb(&mut self, limit: &BatchLimit, lens: &[usize]) {
        self.tasks += 1;
        self.rows += lens.len();
        if let BatchLimit::Tokens { max_seq_len, .. } = limit {
            self.padded = lens
                .iter()
                .map(|&l| padded_len(l, *max_seq_len))
                .fold(self.padded, usize::max);
        }
    }
}
