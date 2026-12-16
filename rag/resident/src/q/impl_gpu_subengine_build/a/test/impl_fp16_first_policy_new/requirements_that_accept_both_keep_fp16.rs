use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::a::name::Name;
use crate::f::path_policy::PathPolicy;
use crate::e::resource_requirements::ResourceRequirements;
use crate::c::fp16::fp16;
use crate::c::fp32_fn::fp32;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::gpu_policy::gpuPolicy;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::half_and_single::half_and_single;
use crate::c::operands::operands;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::policy::policy;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::scorer_scorer::scorerScorer;

#[test]
fn requirements_that_accept_both_keep_fp16() {
    let req = scorerScorer()
        .with_capability(crate::c::operands::operands(), crate::c::fp32_fn::fp32())
        .with_capability(crate::c::operands::operands(), crate::c::fp16::fp16());
    let path = policy().select(&req, &half_and_single(), gpuPolicy()).unwrap();
    assert_eq!(path.dtype, DTypeD::F16);
    let req = scorerScorer().with_capability(crate::c::operands::operands(), crate::c::fp16::fp16());
    let path = policy().select(&req, &half_and_single(), gpuPolicy()).unwrap();
    assert_eq!(path.dtype, DTypeD::F16);
}
