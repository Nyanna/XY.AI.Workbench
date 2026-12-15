use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::f::path_policy::PathPolicy;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::q::impl_gpu_subengine_build::a::default_kernel_names::default_kernel_names;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::gpu_policy::gpuPolicy;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::half_and_single::half_and_single;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::scorer_scorer::scorerScorer;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::single_only::single_only;

#[test]
fn bf16_is_never_chosen() {
    let policy = Fp16FirstPolicy::new(DTypeD::BF16, default_kernel_names());
    for caps in [half_and_single(), single_only()] {
        let path = policy.select(&scorerScorer(), &caps, gpuPolicy()).unwrap();
        assert_eq!(path.dtype, DTypeD::F32);
    }
}
