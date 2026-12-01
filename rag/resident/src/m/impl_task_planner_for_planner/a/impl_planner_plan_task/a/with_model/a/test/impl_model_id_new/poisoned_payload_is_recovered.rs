use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::clone::Clone;

#[test]
fn poisoned_payload_is_recovered() {
    let task = new_taskTask();
    let poisoner = task.clone();
    let _ = std::thread::spawn(move || {
            let _guard = poisoner.inner.payload.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert_eq!(task.claim().unwrap(), "data");
}
