use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_state::TaskState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;
use std::mem::drop;
use std::result::Result::Err;

#[test]
fn busy_when_payload_locked() {
    let task = new_taskTask();
    let guard = task.inner.payload.lock().unwrap();
    assert_eq!(task.claim(), Err(ClaimErrorTask::Busy));
    drop(guard);
    assert_eq!(task.state(), TaskState::Enqueued);
    assert!(task.claim().is_ok());
}
