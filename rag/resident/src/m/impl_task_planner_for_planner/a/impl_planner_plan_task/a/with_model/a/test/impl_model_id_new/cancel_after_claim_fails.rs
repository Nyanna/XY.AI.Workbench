use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;

#[test]
fn cancel_after_claim_fails() {
    let task = new_taskTask();
    task.claim().unwrap();
    assert!(! task.cancel());
    assert_eq!(task.state(), TaskState::Claimed);
}
