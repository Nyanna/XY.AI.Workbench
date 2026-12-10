use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn failed_result() {
    let task = new_taskTask();
    task.claim().unwrap();
    task.complete(Err("boom".to_string())).unwrap();
    assert_eq!(task.result(), Some(Err(TaskError::Failed(& "boom".to_string()))));
}
