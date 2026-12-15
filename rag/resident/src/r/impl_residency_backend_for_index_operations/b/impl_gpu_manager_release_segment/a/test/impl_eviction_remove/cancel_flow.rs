use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_state::TaskState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn cancel_flow() {
    let task = new_taskTask();
    assert!(task.cancel());
    assert!(! task.cancel());
    assert_eq!(task.state(), TaskState::Cancelled);
    assert_eq!(task.result(), Some(Err(TaskError::Cancelled)));
    assert_eq!(task.claim(), Err(ClaimErrorTask::Cancelled));
}
