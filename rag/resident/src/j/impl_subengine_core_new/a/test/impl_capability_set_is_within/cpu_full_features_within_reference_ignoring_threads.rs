use crate::c::capability_set::CapabilitySet;
use crate::a::cpu_features::CpuFeatures;
use crate::a::name::Name;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::all_features::all_features;
use crate::f::detect_capabilities::a::cpu_capabilities::cpu_capabilities::cpu_capabilities;
use crate::j::impl_subengine_core_new::a::cpu_reference::cpu_reference;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::c::int8_vnni::int8_vnni;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::nums::nums;
use crate::f::detect_capabilities::a::reduce_to_kernels::reduce_to_kernels;
use crate::c::scoring_fn::scoring;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::sorted_capability::sortedCapability;
use crate::c::thread_count::thread_count;
use std::clone::Clone;

#[test]
fn cpu_full_features_within_reference_ignoring_threads() {
    let mut caps = cpu_capabilities(all_features(), 6);
    assert_eq!(sortedCapability(nums(& caps, & crate::c::thread_count::thread_count())), vec![1, 2, 4, 6]);
    let reduced = reduce_to_kernels(caps.clone(), &cpu_reference(), "cpu");
    assert_eq!(
        reduced.values(& crate::c::thread_count::thread_count()), caps.values(& crate::c::thread_count::thread_count())
    );
    caps = reduced;
    assert!(has(& caps, crate::c::scoring_fn::scoring(), crate::c::int8_vnni::int8_vnni()));
}
