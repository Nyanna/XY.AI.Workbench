use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::clone::Clone;

#[test]
fn concurrent_claim_and_cancel_are_exclusive() {
    for _ in 0..200 {
        let task = new_taskTask();
        let a = task.clone();
        let b = task.clone();
        let claimer = std::thread::spawn(move || a.claim().is_ok());
        let canceller = std::thread::spawn(move || b.cancel());
        let claimed = claimer.join().unwrap();
        let cancelled = canceller.join().unwrap();
        assert_ne!(claimed, cancelled);
        let expected = if claimed { TaskState::Claimed } else { TaskState::Cancelled };
        assert_eq!(task.state(), expected);
    }
}
