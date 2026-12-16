use crate::c::capability_set::CapabilitySet;
use crate::a::compute_capability::ComputeCapability;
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
use std::cmp::PartialOrd;

pub(crate) fn gpu_capabilities(cc: ComputeCapability) -> CapabilitySet {
    let mut caps = CapabilitySet::new();
    caps.add(operands(), fp32());
    caps.add(accumulator(), fp32());
    caps.add(scoring(), fp32());
    if cc >= MIN_FP16_CC {
        caps.add(operands(), fp16());
        caps.add(accumulator(), fp16());
        caps.add(scoring(), fp16());
    }
    if cc >= MIN_DP4A_CC {
        caps.add(scoring(), int8_dp4a());
    }
    caps.add(fusion(), on());
    caps.add(fusion(), offCapability());
    caps
}

pub(crate) const MIN_DP4A_CC: ComputeCapability = ComputeCapability::new(6, 1);

pub(crate) const MIN_FP16_CC: ComputeCapability = ComputeCapability::new(5, 3);
