use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::fp32_fn::fp32;
use crate::c::operands::operands;

pub(crate) fn shared_caps() -> CapabilitySet {
    CapabilitySet::new().with(crate::c::operands::operands(), crate::c::fp32_fn::fp32())
}
