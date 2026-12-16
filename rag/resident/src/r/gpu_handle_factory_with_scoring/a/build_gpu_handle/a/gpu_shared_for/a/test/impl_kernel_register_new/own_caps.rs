use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::fp32_fn::fp32;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;

pub(crate) fn own_caps() -> CapabilitySet {
    CapabilitySet::new()
        .with(operands(), fp32())
        .with(scoring(), fp32())
}
