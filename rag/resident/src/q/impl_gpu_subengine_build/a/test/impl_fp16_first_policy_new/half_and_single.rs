use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::caps_policy::capsPolicy;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
use crate::c::operands::operands;

pub(crate) fn half_and_single() -> CapabilitySet {
    capsPolicy(&[(crate::c::operands::operands(), crate::c::fp32::fp32()), (crate::c::operands::operands(), crate::c::fp16::fp16())])
}
