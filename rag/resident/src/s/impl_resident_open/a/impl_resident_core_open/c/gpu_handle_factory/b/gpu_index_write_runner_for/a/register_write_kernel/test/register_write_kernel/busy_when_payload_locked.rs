use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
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
