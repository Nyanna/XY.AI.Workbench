use crate::b::complete_error::CompleteError;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::result::result;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::task_fn::task;

#[test]
#[cfg(not(debug_assertions))]
fn second_completion_keeps_first_result() {
    let task = new_taskTask();
    task.claim().unwrap();
    task.complete(Ok(1)).unwrap();
    assert_eq!(
        task.complete(Ok(2)), Err(CompleteError::NotClaimed(TaskState::Completed))
    );
    assert_eq!(task.result(), Some(Ok(& 1)));
}
