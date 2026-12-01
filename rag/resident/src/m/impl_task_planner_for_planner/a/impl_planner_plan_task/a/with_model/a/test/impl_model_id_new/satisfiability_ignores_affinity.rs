use crate::c::affinity::Affinity;
use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::base_resource::baseResource;
use std::clone::Clone;

#[test]
fn satisfiability_ignores_affinity() {
    let a = baseResource().with_capability("a", "x");
    let b = a.clone().with_affinity(Affinity::Device(DeviceHandle::Gpu(1)));
    let dev = CapabilitySet::new().with("a", "x");
    assert!(a.is_satisfied_by(DeviceKind::Cpu, & dev));
    assert!(b.is_satisfied_by(DeviceKind::Cpu, & dev));
    assert!(! a.is_satisfied_by(DeviceKind::Cpu, & CapabilitySet::new()));
    assert!(baseResource().is_satisfied_by(DeviceKind::Gpu, & CapabilitySet::new()));
}
