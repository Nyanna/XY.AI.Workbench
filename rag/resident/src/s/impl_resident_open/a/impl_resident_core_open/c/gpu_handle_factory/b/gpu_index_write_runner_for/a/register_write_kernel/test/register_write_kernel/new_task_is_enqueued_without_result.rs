use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::test_task_task::TestTaskTask;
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
