use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::new_task_task::new_taskTask;
use std::sync::atomic::Ordering;

#[test]
#[should_panic(expected = "invalid value")]
fn invalid_state_panics() {
    let task = new_taskTask();
    task.inner.state.store(200, Ordering::SeqCst);
    let _ = task.state();
}
