use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::accumulator::accumulator;
use crate::c::fp16::fp16;
use crate::c::fp32_fn::fp32;
use crate::c::fusion::fusion;
use crate::c::int8_dp4a::int8_dp4a;
use crate::c::off_capability::offCapability;
use crate::c::on_::on;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use std::clone::Clone;

/// Upper bound of what any GPU backend may support.
pub(crate) fn gpu_reference() -> CapabilitySet {
    
    
    let mut s = CapabilitySet::new();
    for v in [fp32(), fp16()] {
        s.add(operands(), v.clone());
        s.add(accumulator(), v);
    }
    for v in [fp32(), fp16(), int8_dp4a()] {
        s.add(scoring(), v);
    }
    for v in [on(), offCapability()] {
        s.add(fusion(), v);
    }
    s
}

#[cfg(test)]
#[path = "test/gpu_reference.rs"]
mod tests;
