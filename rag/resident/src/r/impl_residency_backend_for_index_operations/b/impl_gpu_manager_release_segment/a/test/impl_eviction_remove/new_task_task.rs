use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::test_task_task::TestTaskTask;
use std::default::Default;
use std::string::ToString;

pub(crate) fn new_taskTask() -> TestTaskTask {
    Task::new("data".to_string(), TaskParams::default())
}
