use crate::c::affinity::Affinity;
use crate::c::capability_set::CapabilitySet;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::base_resource::baseResource;

#[test]
fn new_has_defaults() {
    let r = baseResource();
    assert!(r.model().is_none() && r.index().is_none() && r.affinity().is_none());
    assert!(r.capabilities().is_empty());
}
