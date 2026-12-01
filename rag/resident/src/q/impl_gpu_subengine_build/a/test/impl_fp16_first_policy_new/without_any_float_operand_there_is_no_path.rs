use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::device_handle::DeviceHandle;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::a::name::Name;
use crate::f::path_policy::PathPolicy;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::caps_policy::capsPolicy;
#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::gpu_policy::gpuPolicy;
use crate::c::int8_dp4a::int8_dp4a;
#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::policy::policy;
#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::scorer::scorer;
use crate::c::scoring_fn::scoring;

#[test]
fn without_any_float_operand_there_is_no_path() {
    assert!(policy().select(&scorer(), &CapabilitySet::new(), gpuPolicy()).is_none());
    let int8 = capsPolicy(&[(crate::c::scoring_fn::scoring(), crate::c::int8_dp4a::int8_dp4a())]);
    assert!(policy().select(&scorer(), &int8, gpuPolicy()).is_none());
}
