use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::accumulator::accumulator;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::j::impl_subengine_core_new::a::cpu_reference::cpu_reference;
use crate::d::impl_load_policy_apply_profile::a::density::density;
use crate::j::impl_subengine_core_new::a::gpu_reference::gpu_reference;
use crate::c::int8_dp4a::int8_dp4a;
use crate::c::scoring_fn::scoring;

#[test]
fn reference_sets() {
    let gpu = gpu_reference();
    let cpu = cpu_reference();
    assert_eq!(gpu, gpu_reference());
    assert!(cpu.is_within(&cpu));
    assert!(!cpu.is_within(&gpu));
    assert!(CapabilitySet::new().with(crate::c::scoring_fn::scoring(), crate::c::int8_dp4a::int8_dp4a()).is_within(&gpu));
    assert!(cpu.values(&crate::c::batch_size_capability::batch_sizeCapability()).is_none());
    assert!(gpu.values(&crate::d::impl_load_policy_apply_profile::a::density::density()).is_none());
    assert_eq!(gpu.values(&crate::c::scoring_fn::scoring()).unwrap().len(), 3);
    assert_eq!(cpu.values(&crate::c::scoring_fn::scoring()).unwrap().len(), 3);
    assert!(cpu.values(&crate::c::accumulator::accumulator()).is_none());
}
