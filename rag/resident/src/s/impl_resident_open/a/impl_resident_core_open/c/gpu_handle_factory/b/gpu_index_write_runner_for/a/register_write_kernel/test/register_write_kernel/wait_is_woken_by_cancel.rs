use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
use std::clone::Clone;
use std::result::Result::Err;
use tokio::runtime::Builder;
use tokio::test;
use tokio::spawn;
use tokio::task::yield_now;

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
