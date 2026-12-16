use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::fp32_fn::fp32;
use crate::c::fusion::fusion;
use crate::c::int8::int8;
use crate::c::on_::on;
use crate::f::detect_capabilities::a::reduce_to_kernels::reduce_to_kernels;
use crate::c::scoring_fn::scoring;
use std::clone::Clone;

#[test]
fn reduce_removes_empty_axis_and_never_adds() {
    let caps = CapabilitySet::new().with(crate::c::scoring_fn::scoring(), crate::c::int8::int8());
    let kernels = CapabilitySet::new()
        .with(crate::c::scoring_fn::scoring(), crate::c::fp32_fn::fp32())
        .with(crate::c::fusion::fusion(), crate::c::on_::on());
    let out = reduce_to_kernels(caps.clone(), &kernels, "cpu");
    assert!(out.is_empty());
    assert!(out.values(& crate::c::fusion::fusion()).is_none());
    assert!(out.is_within(& caps));
}
