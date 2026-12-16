use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
use std::result::Result::Err;

#[test]
fn claim_moves_data_once() {
    let task = new_taskTask();
    assert_eq!(task.claim().unwrap(), "data");
    assert_eq!(task.claim(), Err(ClaimErrorTask::NotEnqueued(TaskState::Claimed)));
}
