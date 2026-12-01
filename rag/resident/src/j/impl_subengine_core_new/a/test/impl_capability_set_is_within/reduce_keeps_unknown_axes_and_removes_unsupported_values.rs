use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::fp32::fp32;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::c::int8::int8;
use crate::f::detect_capabilities::a::reduce_to_kernels::reduce_to_kernels;
use crate::c::scoring_fn::scoring;
use crate::c::thread_count::thread_count;

#[test]
fn reduce_keeps_unknown_axes_and_removes_unsupported_values() {
    let caps = CapabilitySet::new()
        .with(crate::c::scoring_fn::scoring(), crate::c::fp32::fp32())
        .with(crate::c::scoring_fn::scoring(), crate::c::int8::int8())
        .with(crate::c::thread_count::thread_count(), Name::from_number(4));
    let kernels = CapabilitySet::new().with(crate::c::scoring_fn::scoring(), crate::c::fp32::fp32());
    let out = reduce_to_kernels(caps, &kernels, "cpu");
    assert!(has(& out, crate::c::scoring_fn::scoring(), crate::c::fp32::fp32()));
    assert!(! has(& out, crate::c::scoring_fn::scoring(), crate::c::int8::int8()));
    assert!(has(& out, crate::c::thread_count::thread_count(), Name::from_number(4)));
}
