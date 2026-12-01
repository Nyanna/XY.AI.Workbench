use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn failed_result() {
    let task = new_taskTask();
    task.claim().unwrap();
    task.complete(Err("boom".to_string())).unwrap();
    assert_eq!(task.result(), Some(Err(TaskError::Failed(& "boom".to_string()))));
}
