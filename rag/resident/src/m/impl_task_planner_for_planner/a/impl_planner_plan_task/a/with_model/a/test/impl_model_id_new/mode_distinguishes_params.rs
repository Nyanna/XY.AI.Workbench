use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::f::operation_params::OperationParams;
use crate::e::resource_requirements::ResourceRequirements;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reqs::reqs;
use std::clone::Clone;
use std::option::Option::Some;

#[test]
fn mode_distinguishes_params() {
    let p = OperationParams::new(reqs());
    let query = p.clone().with_mode(Query);
    let passage = p.clone().with_mode(Passage);
    assert_eq!(query.mode(), Some(Query));
    assert_ne!(query, passage);
    assert_ne!(query, p);
}
