use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_target::MockTarget;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::task_fn::task;
use std::default::Default;
use std::sync::Arc;

#[test]
fn debug_shows_target_presence_only() {
    let tg = Arc::new(MockTarget::default());
    let s = format!("{:?}", task("a").with_target(tg));
    assert!(s.contains("target: true"));
    assert!(format!("{:?}", task("a")) .contains("target: false"));
}
