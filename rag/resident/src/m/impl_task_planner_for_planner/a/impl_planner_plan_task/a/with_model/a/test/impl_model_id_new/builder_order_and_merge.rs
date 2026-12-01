use crate::c::capability_set::CapabilitySet;
use crate::a::model_id::ModelId;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::base_resource::baseResource;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::Ordering;

#[test]
fn builder_order_and_merge() {
    let x = baseResource().with_capability("a", "1").with_capability("b", "2");
    let y = baseResource()
        .with_capabilities(CapabilitySet::new().with("b", "2"))
        .with_capability("a", "1");
    assert_eq!(x, y);
    assert_eq!(x.cmp(& y), Ordering::Equal);
    let z = x.clone().with_model(ModelId::new("m1")).with_model(ModelId::new("m2"));
    assert_eq!(z.model().unwrap().as_str(), "m2");
}
