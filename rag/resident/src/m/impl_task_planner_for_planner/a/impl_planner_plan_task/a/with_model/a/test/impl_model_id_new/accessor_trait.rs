use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::op_::Op;
use crate::e::resource_requirements::ResourceRequirements;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::base_resource::baseResource;

#[test]
fn accessor_trait() {
    let op = Op(baseResource());
    assert_eq!(op.resource_requirements(), op.resource_requirements());
}
