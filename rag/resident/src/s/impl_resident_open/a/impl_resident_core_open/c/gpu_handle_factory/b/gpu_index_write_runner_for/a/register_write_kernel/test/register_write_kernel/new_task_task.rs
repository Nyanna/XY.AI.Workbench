use crate::f::task::Task;
use crate::a::task_params::TaskParams;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::test_task_task::TestTaskTask;
use std::default::Default;
use std::string::ToString;

pub(crate) fn new_taskTask() -> TestTaskTask {
    Task::new("data".to_string(), TaskParams::default())
}
