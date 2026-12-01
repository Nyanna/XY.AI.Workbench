use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::task_fn::task;
use std::string::ToString;

#[test]
fn backend_count_mismatch() {
    let mut b = MockBackendEmbedding::new();
    b.wrong_count = true;
    let e = task(vec!["a".to_string(), "b".to_string()]).run(&b).unwrap_err();
    assert_eq!(e, EmbeddingError::CountMismatch { expected : 2, got : 1 });
}
