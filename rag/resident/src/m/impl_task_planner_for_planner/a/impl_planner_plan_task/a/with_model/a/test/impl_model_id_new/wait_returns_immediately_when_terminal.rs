use crate::f::task::Task;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::result::Result::Err;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn wait_returns_immediately_when_terminal() {
    let task = new_taskTask();
    task.cancel();
    assert_eq!(task.wait(). await, Err(TaskError::Cancelled));
}
