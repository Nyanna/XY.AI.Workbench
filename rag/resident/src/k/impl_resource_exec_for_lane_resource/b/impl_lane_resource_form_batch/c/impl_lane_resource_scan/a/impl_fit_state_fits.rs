use crate::a::batch_limit::BatchLimit;
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_form_batch::a::fit_state::FitState;
use crate::a::padded_len::padded_len::padded_len;
use std::cmp::Ord;
use std::iter::Iterator;

impl FitState {
    pub(crate) fn fits(&self, limit: &BatchLimit, lens: &[usize]) -> bool {
        match limit {
            BatchLimit::Tasks(n) => self.tasks < *n,
            BatchLimit::Tokens { token_budget, max_seq_len, .. } => {
                if lens.is_empty() {
                    return true;
                }
                let p = lens
                    .iter()
                    .map(|&l| padded_len(l, *max_seq_len))
                    .fold(self.padded, usize::max);
                self.rows.saturating_add(lens.len()).saturating_mul(p) <= *token_budget
            }
        }
    }
}
