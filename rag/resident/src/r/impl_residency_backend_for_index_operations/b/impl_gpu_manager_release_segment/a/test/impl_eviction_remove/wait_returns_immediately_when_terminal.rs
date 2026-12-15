use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;
use std::result::Result::Err;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn wait_returns_immediately_when_terminal() {
    let task = new_taskTask();
    task.cancel();
    assert_eq!(task.wait(). await, Err(TaskError::Cancelled));
}
