use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
use std::result::Result::Ok;

#[test]
#[cfg(debug_assertions)]
#[should_panic]
fn second_completion_panics_in_debug() {
    let task = new_taskTask();
    task.claim().unwrap();
    task.complete(Ok(1)).unwrap();
    let _ = task.complete(Ok(2));
}
