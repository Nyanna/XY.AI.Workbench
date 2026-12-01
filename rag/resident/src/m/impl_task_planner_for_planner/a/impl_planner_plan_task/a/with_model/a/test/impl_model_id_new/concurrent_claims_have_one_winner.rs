use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn concurrent_claims_have_one_winner() {
    let task = new_taskTask();
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let task = task.clone();
            std::thread::spawn(move || task.claim().is_ok())
        })
        .collect();
    let wins = handles.into_iter().map(|h| h.join().unwrap()).filter(|w| *w).count();
    assert_eq!(wins, 1);
}
