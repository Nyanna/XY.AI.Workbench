use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::d_type::DType;
use crate::a::device_handle::DeviceHandle;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::a::lane_kind::LaneKind;
use crate::f::path_policy::PathPolicy;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::variant::Variant;
#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::gpu_policy::gpuPolicy;
#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::half_and_single::half_and_single;
#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::policy::policy;
#[cfg(test)]
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::scorer::scorer;
use std::default::Default;

#[test]
fn fp16_is_the_default_path() {
    let path = policy().select(&scorer(), &half_and_single(), gpuPolicy()).unwrap();
    assert_eq!(path.kernel, "score_dot");
    assert_eq!(path.dtype, DType::F16);
    assert_eq!(path.variant, Variant::default());
    assert_eq!(path.lane, LaneKind::Query);
}
