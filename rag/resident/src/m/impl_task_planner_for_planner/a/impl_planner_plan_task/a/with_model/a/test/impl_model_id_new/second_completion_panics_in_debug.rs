use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::result::Result::Ok;

#[test]
#[cfg(debug_assertions)]
#[should_panic]
fn second_completion_panics_in_debug() {
    let task = new_taskTask();
    task.claim().unwrap();
    task.complete(Ok(1)).unwrap();
    let _ = task.complete(Ok(2));
}
