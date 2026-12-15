use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
use std::clone::Clone;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::vec::Vec;
use tokio::runtime::Builder;
use tokio::test;
use tokio::spawn;
use tokio::task::yield_now;

#[tokio::test]
async fn wait_is_woken_by_complete() {
    let task = new_taskTask();
    let waiters: Vec<_> = (0..4)
        .map(|_| {
            let t = task.clone();
            spawn(async move { t.wait().await.map(|v| *v).map_err(|_| ()) })
        })
        .collect();
    yield_now().await;
    task.claim().unwrap();
    task.complete(Ok(5)).unwrap();
    for w in waiters {
        assert_eq!(w. await .unwrap(), Ok(5));
    }
}
