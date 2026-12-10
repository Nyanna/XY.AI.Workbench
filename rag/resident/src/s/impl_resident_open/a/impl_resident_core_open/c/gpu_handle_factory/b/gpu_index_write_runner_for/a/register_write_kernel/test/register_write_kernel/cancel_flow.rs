use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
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
