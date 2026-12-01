#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use crate::a::task_params::TaskParams;
use std::clone::Clone;
use std::vec::Vec;

impl MockQueue {
    pub(crate) fn logged(&self) -> Vec<(Data, TaskParams)> {
        self.log.lock().unwrap().clone()
    }
}
