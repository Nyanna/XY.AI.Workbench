use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;
use std::clone::Clone;
use std::result::Result::Err;
use tokio::runtime::Builder;
use tokio::spawn;
use tokio::task::yield_now;
use tokio::test;

#[tokio::test]
async fn wait_is_woken_by_cancel() {
    let task = new_taskTask();
    let t = task.clone();
    let waiter = spawn(async move {
        matches!(t.wait(). await, Err(TaskError::Cancelled))
    });
    yield_now().await;
    assert!(task.cancel());
    assert!(waiter. await .unwrap());
}
