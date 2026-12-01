use crate::a::batch_limit::BatchLimit;
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_form_batch::a::fit_state::FitState;

impl FitState {
    pub(crate) fn is_full(&self, limit: &BatchLimit) -> bool {
        matches!(limit, BatchLimit::Tasks(n) if self.tasks >= * n)
    }
}
