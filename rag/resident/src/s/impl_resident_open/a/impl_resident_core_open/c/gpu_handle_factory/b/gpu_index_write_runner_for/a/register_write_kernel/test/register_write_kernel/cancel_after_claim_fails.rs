use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;

#[test]
fn cancel_after_claim_fails() {
    let task = new_taskTask();
    task.claim().unwrap();
    assert!(! task.cancel());
    assert_eq!(task.state(), TaskState::Claimed);
}
