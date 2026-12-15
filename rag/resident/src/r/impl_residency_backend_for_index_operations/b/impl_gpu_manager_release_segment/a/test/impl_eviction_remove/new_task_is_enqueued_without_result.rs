use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::test_task_task::TestTaskTask;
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
