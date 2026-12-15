use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;

#[test]
fn cancel_after_claim_fails() {
    let task = new_taskTask();
    task.claim().unwrap();
    assert!(! task.cancel());
    assert_eq!(task.state(), TaskState::Claimed);
}
