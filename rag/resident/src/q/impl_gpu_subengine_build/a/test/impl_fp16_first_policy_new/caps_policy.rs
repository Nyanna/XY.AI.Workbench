#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::axis_policy::AxisPolicy;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::value_policy::ValuePolicy;
use std::iter::Iterator;

pub(crate) fn capsPolicy(values: &[(AxisPolicy, ValuePolicy)]) -> CapabilitySet {
    values.iter().cloned().collect()
}
