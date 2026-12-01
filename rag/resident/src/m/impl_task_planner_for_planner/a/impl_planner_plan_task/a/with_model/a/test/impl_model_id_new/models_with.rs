#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::model::MODEL;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use std::string::ToString;

pub(crate) fn models_with(descriptor: ModelDescriptor) -> ModelDescriptors {
    let mut map = ModelDescriptors::new();
    map.insert(MODEL.to_string(), descriptor);
    map
}
