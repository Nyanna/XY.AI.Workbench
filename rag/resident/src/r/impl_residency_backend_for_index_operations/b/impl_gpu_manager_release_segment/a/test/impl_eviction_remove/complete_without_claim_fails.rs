use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_state::TaskState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn complete_without_claim_fails() {
    let task = new_taskTask();
    assert_eq!(
        task.complete(Ok(1)), Err(CompleteError::NotClaimed(TaskState::Enqueued))
    );
    assert!(task.result().is_none());
    let cancelled = new_taskTask();
    cancelled.cancel();
    assert_eq!(
        cancelled.complete(Ok(1)), Err(CompleteError::NotClaimed(TaskState::Cancelled))
    );
    assert!(cancelled.result().is_some());
}
