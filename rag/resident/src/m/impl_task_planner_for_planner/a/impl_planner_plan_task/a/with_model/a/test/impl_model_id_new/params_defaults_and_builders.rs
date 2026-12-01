use crate::a::embedding_mode::EmbeddingMode;
use crate::f::operation_params::OperationParams;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reqs::reqs;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn params_defaults_and_builders() {
    let p = OperationParams::new(reqs());
    assert_eq!(p.top_k(), None);
    assert_eq!(p.dimension(), None);
    assert_eq!(p.mode(), None);
    assert_ne!(p, p.clone().with_top_k(3));
    assert_ne!(p.clone().with_top_k(3), p.clone().with_top_k(4));
    assert_eq!(p.clone().with_dimension(8).dimension(), Some(8));
    assert_eq!(p.requirements(), &reqs());
}
