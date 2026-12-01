use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::task_fn::task;

#[test]
fn single_text_yields_list_of_one() {
    let b = MockBackendEmbedding::new();
    let r = task("abc").run(&b).unwrap();
    assert_eq!(r.as_embeddings().unwrap(), & [vec![3.0, 1.0]]);
}
