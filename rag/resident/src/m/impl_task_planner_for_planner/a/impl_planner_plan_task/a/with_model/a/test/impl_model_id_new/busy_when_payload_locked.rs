use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::mem::drop;
use std::result::Result::Err;

#[test]
fn busy_when_payload_locked() {
    let task = new_taskTask();
    let guard = task.inner.payload.lock().unwrap();
    assert_eq!(task.claim(), Err(ClaimErrorTask::Busy));
    drop(guard);
    assert_eq!(task.state(), TaskState::Enqueued);
    assert!(task.claim().is_ok());
}
