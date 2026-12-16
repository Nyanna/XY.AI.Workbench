use crate::b::complete_error::CompleteError;
use crate::a::task_state::TaskState;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::result::result;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::task_fn::task;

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
