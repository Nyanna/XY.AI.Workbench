use crate::f::task::Task;
use crate::a::task_params::TaskParams;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::test_task_task::TestTaskTask;
use std::default::Default;
use std::string::ToString;

pub(crate) fn new_taskTask() -> TestTaskTask {
    Task::new("data".to_string(), TaskParams::default())
}
