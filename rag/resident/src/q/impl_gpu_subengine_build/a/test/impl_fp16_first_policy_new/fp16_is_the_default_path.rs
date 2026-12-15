use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::a::lane_kind::LaneKind;
use crate::f::path_policy::PathPolicy;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::variant::Variant;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::gpu_policy::gpuPolicy;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::half_and_single::half_and_single;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::policy::policy;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::scorer_scorer::scorerScorer;
use std::default::Default;

#[test]
fn fp16_is_the_default_path() {
    let path = policy().select(&scorerScorer(), &half_and_single(), gpuPolicy()).unwrap();
    assert_eq!(path.kernel, "score_dot");
    assert_eq!(path.dtype, DTypeD::F16);
    assert_eq!(path.variant, Variant::default());
    assert_eq!(path.lane, LaneKind::Query);
}
