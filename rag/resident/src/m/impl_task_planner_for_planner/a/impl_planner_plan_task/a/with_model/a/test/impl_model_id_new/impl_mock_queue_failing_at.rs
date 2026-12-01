#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use std::option::Option::Some;

impl MockQueue {
    pub(crate) fn failing_at(mut self, n: usize) -> Self {
        self.fail_at = Some(n);
        self
    }
}
