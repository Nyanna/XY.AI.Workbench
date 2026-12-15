use crate::c::affinity::Affinity;
use crate::a::arena_kind::ArenaKind;
use crate::a::device_handle::DeviceHandle;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::generation::Generation;
use crate::a::model_id::ModelId;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::base_resource::baseResource;
use std::cmp::PartialOrd;
use std::convert::From;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::c::affinity::Affinity::Device;
use crate::c::affinity::Affinity::Region;

#[test]
fn ordering_rules() {
    let none = baseResource();
    let some = baseResource().with_model(ModelId::from("m"));
    assert!(none < some);
    let r = Region(
        RegionHandle::new(Weights, 0, 1, Generation(0)).unwrap(),
    );
    let c = Device(CpuHandle);
    let g0 = Device(GpuHandle(0));
    let g1 = Device(GpuHandle(1));
    assert!(r < c && c < g0 && g0 < g1);
    assert!(baseResource() < baseResource().with_affinity(c));
    assert!(
        ResourceRequirements::new(ResourceKind::Tokenizer, ExecutionEnvironment::Any) <
        ResourceRequirements::new(ResourceKind::Index, ExecutionEnvironment::CpuOnly)
    );
}
