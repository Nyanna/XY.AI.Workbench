use crate::a::backend_error_embedding::BackendErrorEmbedding;
use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_backend_embedding::MockBackendEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_target::MockTarget;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::task_fn::task;
use std::clone::Clone;
use std::convert::Into;
use std::default::Default;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn backend_error_skips_target() {
    let mut b = MockBackendEmbedding::new();
    b.fail = true;
    let tg = Arc::new(MockTarget::default());
    let e = task("a").with_target(tg.clone()).run(&b).unwrap_err();
    assert_eq!(e, EmbeddingError::Backend(BackendErrorEmbedding("boom".into())));
    assert_eq!(tg.calls.load(Ordering::SeqCst), 0);
}
