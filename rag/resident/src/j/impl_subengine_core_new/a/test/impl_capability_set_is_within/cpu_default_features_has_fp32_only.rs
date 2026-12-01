use crate::c::capability_set::CapabilitySet;
use crate::a::cpu_features::CpuFeatures;
use crate::a::name::Name;
use crate::c::accumulator::accumulator;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::f::detect_capabilities::a::cpu_capabilities::cpu_capabilities::cpu_capabilities;
use crate::c::fp32::fp32;
use crate::c::fusion::fusion;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::nums::nums;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use crate::c::thread_count::thread_count;
use crate::c::tile_size::tile_size;
use std::default::Default;

#[test]
fn cpu_default_features_has_fp32_only() {
    let caps = cpu_capabilities(CpuFeatures::default(), 0);
    assert!(has(& caps, crate::c::operands::operands(), crate::c::fp32::fp32()));
    assert!(has(& caps, crate::c::scoring_fn::scoring(), crate::c::fp32::fp32()));
    assert_eq!(caps.values(& crate::c::operands::operands()).unwrap().len(), 1);
    assert_eq!(caps.values(& crate::c::scoring_fn::scoring()).unwrap().len(), 1);
    assert_eq!(nums(& caps, & crate::c::thread_count::thread_count()), vec![1]);
    assert!(caps.values(& crate::c::accumulator::accumulator()).is_none());
    assert!(caps.values(& crate::c::fusion::fusion()).is_none());
    assert!(caps.values(& crate::c::batch_size_capability::batch_sizeCapability()).is_none());
    assert!(caps.values(& crate::c::tile_size::tile_size()).is_none());
}
