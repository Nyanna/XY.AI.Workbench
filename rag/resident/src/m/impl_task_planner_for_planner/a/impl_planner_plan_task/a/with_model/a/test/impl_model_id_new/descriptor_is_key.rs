use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::e::resource_requirements::ResourceRequirements;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reqs::reqs;
use std::clone::Clone;
use std::collections::HashSet;
use crate::a::operation_kind::OperationKind::Pooling;
use crate::a::operation_kind::OperationKind::TopK;

#[test]
fn descriptor_is_key() {
    let a = OperationDescriptor::new(TopK, OperationParams::new(reqs()));
    let b = OperationDescriptor::new(TopK, OperationParams::new(reqs()));
    let c = OperationDescriptor::new(Pooling, OperationParams::new(reqs()));
    assert_eq!(a, b);
    assert_ne!(a, c);
    let mut set = HashSet::new();
    set.insert(a.clone());
    assert!(set.contains(&b));
    assert!(!set.contains(&c));
    assert_eq!(a.requirements(), a.params().requirements());
}
