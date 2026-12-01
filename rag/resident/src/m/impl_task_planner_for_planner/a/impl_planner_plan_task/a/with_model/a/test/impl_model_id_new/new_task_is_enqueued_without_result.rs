use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::test_task_task::TestTaskTask;
use std::clone::Clone;
use std::convert::Into;

#[test]
fn new_task_is_enqueued_without_result() {
    let params = TaskParams { priority: 3 };
    let task: TestTaskTask = Task::new("x".into(), params.clone());
    assert_eq!(task.state(), TaskState::Enqueued);
    assert!(task.result().is_none());
    assert_eq!(task.params(), & params);
}
