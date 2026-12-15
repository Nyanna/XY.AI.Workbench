use crate::b::complete_error::CompleteError;
use crate::a::task_state::TaskState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::result::result;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::task_fn::task;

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
