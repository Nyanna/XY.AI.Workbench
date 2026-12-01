use crate::f::task::Task;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::clone::Clone;
use std::result::Result::Err;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn wait_is_woken_by_cancel() {
    let task = new_taskTask();
    let t = task.clone();
    let waiter = tokio::spawn(async move {
        matches!(t.wait(). await, Err(TaskError::Cancelled))
    });
    tokio::task::yield_now().await;
    assert!(task.cancel());
    assert!(waiter. await .unwrap());
}
