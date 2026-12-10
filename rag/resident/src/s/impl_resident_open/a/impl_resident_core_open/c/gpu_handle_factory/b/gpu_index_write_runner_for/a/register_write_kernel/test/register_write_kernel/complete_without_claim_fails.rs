use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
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
