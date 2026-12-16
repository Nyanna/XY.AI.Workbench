use crate::c::capability_set::CapabilitySet;
use crate::a::device_kind::DeviceKind;
use crate::a::name::Name;
use crate::c::fp16::fp16;
use crate::c::fp32_fn::fp32;
use crate::c::operands::operands;
use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;
use crate::c::scoring_fn::scoring;

#[test]
fn capabilities_exact() {
    let cpu = CapabilitySet::new()
        .with(crate::c::operands::operands(), crate::c::fp32_fn::fp32())
        .with(crate::c::scoring_fn::scoring(), crate::c::fp32_fn::fp32());
    assert_eq!(precision_capabilities(DeviceKind::Cpu), cpu);
    let gpu = CapabilitySet::new()
        .with(crate::c::operands::operands(), crate::c::fp32_fn::fp32())
        .with(crate::c::operands::operands(), crate::c::fp16::fp16())
        .with(crate::c::scoring_fn::scoring(), crate::c::fp32_fn::fp32())
        .with(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16());
    assert_eq!(precision_capabilities(DeviceKind::Gpu), gpu);
}
