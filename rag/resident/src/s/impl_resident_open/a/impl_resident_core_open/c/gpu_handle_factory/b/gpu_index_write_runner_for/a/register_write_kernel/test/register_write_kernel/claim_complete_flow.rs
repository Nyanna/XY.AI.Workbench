use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn claim_complete_flow() {
    let task = new_taskTask();
    let other = task.clone();
    assert_eq!(task.claim().unwrap(), "data");
    assert_eq!(other.state(), TaskState::Claimed);
    assert!(other.result().is_none());
    assert!(! task.cancel());
    assert!(task.claim().is_err());
    task.complete(Ok(7)).unwrap();
    assert_eq!(other.result(), Some(Ok(& 7)));
}
