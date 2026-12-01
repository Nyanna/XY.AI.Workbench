use crate::f::has_resource_requirements::HasResourceRequirements;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::op_::Op;
use crate::e::resource_requirements::ResourceRequirements;

impl HasResourceRequirements for Op {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.0
    }
}
