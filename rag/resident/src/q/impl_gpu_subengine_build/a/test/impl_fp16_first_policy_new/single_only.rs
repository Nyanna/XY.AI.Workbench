use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::caps_policy::capsPolicy;
use crate::c::fp32_fn::fp32;
use crate::c::operands::operands;

pub(crate) fn single_only() -> CapabilitySet {
    capsPolicy(&[(crate::c::operands::operands(), crate::c::fp32_fn::fp32())])
}
