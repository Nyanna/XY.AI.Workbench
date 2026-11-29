use super::*;
use crate::resident::_d::_c::_b::_a::_9::_8::_7::_6::_5::_4::_3::a::region_handle::Generation;
use crate::resident::_d::_c::_b::_a::_9::_8::_7::_6::_5::_4::_3::_2::a::arenas::ArenaKind;
use std::collections::{BTreeMap, HashMap};
#[test]
fn requirement_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<ResourceRequirements>();
    check::<ResourceKind>();
    check::<ExecutionEnvironment>();
    check::<ModelId>();
    check::<IndexId>();
    check::<Affinity>();
}
fn baseResource() -> ResourceRequirements {
    ResourceRequirements::new(ResourceKind::Encoder, ExecutionEnvironment::Any)
}
#[test]
fn new_has_defaults() {
    let r = baseResource();
    assert!(r.model().is_none() && r.index().is_none() && r.affinity().is_none());
    assert!(r.capabilities().is_empty());
}
#[test]
fn environment_accepts() {
    assert!(ExecutionEnvironment::Any.accepts(DeviceKind::Cpu));
    assert!(ExecutionEnvironment::Any.accepts(DeviceKind::Gpu));
    assert!(ExecutionEnvironment::CpuOnly.accepts(DeviceKind::Cpu));
    assert!(! ExecutionEnvironment::CpuOnly.accepts(DeviceKind::Gpu));
    assert!(ExecutionEnvironment::GpuOnly.accepts(DeviceKind::Gpu));
    assert!(! ExecutionEnvironment::GpuOnly.accepts(DeviceKind::Cpu));
}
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
#[test]
fn ordering_rules() {
    let none = baseResource();
    let some = baseResource().with_model(ModelId::from("m"));
    assert!(none < some);
    let r = Affinity::Region(
        RegionHandle::new(ArenaKind::Weights, 0, 1, Generation(0)).unwrap(),
    );
    let c = Affinity::Device(DeviceHandle::Cpu);
    let g0 = Affinity::Device(DeviceHandle::Gpu(0));
    let g1 = Affinity::Device(DeviceHandle::Gpu(1));
    assert!(r < c && c < g0 && g0 < g1);
    assert!(baseResource() < baseResource().with_affinity(c));
    assert!(
        ResourceRequirements::new(ResourceKind::Tokenizer, ExecutionEnvironment::Any) <
        ResourceRequirements::new(ResourceKind::Index, ExecutionEnvironment::CpuOnly)
    );
}
#[test]
fn usable_as_map_key() {
    let k = baseResource().with_index(IndexId::new("i"));
    let mut h = HashMap::new();
    h.insert(k.clone(), 1);
    let mut b = BTreeMap::new();
    b.insert(k.clone(), 2);
    assert_eq!(h[& k], 1);
    assert_eq!(b[& k], 2);
    assert_eq!(format!("{}", IndexId::from(String::from("i"))), "i");
}
struct Op(ResourceRequirements);
impl HasResourceRequirements for Op {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.0
    }
}
#[test]
fn accessor_trait() {
    let op = Op(baseResource());
    assert_eq!(op.resource_requirements(), op.resource_requirements());
}
