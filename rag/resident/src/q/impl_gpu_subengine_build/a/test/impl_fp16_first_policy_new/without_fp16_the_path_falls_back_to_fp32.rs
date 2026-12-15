use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::f::path_policy::PathPolicy;
use crate::e::resource_requirements::ResourceRequirements;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::gpu_policy::gpuPolicy;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::policy::policy;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::scorer_scorer::scorerScorer;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::single_only::single_only;

#[test]
fn without_fp16_the_path_falls_back_to_fp32() {
    let path = policy().select(&scorerScorer(), &single_only(), gpuPolicy()).unwrap();
    assert_eq!(path.dtype, DTypeD::F32);
}
