use crate::a::batch_limit::BatchLimit;
use crate::g::impl_batch_source_form_batch::a::fit_state::FitState;

impl FitState {
    pub(crate) fn is_full(&self, limit: &BatchLimit) -> bool {
        matches!(limit, BatchLimit::Tasks(n) if self.tasks >= * n)
    }
}
