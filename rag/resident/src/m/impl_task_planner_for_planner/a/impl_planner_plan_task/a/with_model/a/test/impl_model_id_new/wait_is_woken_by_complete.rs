use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::clone::Clone;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::vec::Vec;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn wait_is_woken_by_complete() {
    let task = new_taskTask();
    let waiters: Vec<_> = (0..4)
        .map(|_| {
            let t = task.clone();
            tokio::spawn(async move { t.wait().await.map(|v| *v).map_err(|_| ()) })
        })
        .collect();
    tokio::task::yield_now().await;
    task.claim().unwrap();
    task.complete(Ok(5)).unwrap();
    for w in waiters {
        assert_eq!(w. await .unwrap(), Ok(5));
    }
}
