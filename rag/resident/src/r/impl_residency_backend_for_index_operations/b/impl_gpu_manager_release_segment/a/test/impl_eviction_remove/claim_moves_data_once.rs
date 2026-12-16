use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;
use std::result::Result::Err;

#[test]
fn claim_moves_data_once() {
    let task = new_taskTask();
    assert_eq!(task.claim().unwrap(), "data");
    assert_eq!(task.claim(), Err(ClaimErrorTask::NotEnqueued(TaskState::Claimed)));
}
