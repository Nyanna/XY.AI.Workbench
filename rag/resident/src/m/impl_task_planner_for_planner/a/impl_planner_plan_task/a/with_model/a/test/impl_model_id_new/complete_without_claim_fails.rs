use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn complete_without_claim_fails() {
    let task = new_taskTask();
    assert_eq!(
        task.complete(Ok(1)), Err(CompleteError::NotClaimed(TaskState::Enqueued))
    );
    assert!(task.result().is_none());
    let cancelled = new_taskTask();
    cancelled.cancel();
    assert_eq!(
        cancelled.complete(Ok(1)), Err(CompleteError::NotClaimed(TaskState::Cancelled))
    );
    assert!(cancelled.result().is_some());
}
