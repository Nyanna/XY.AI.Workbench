use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::device_handle::DeviceHandle;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::f::path_policy::PathPolicy;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::gpu_policy::gpuPolicy;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::half_and_single::half_and_single;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::policy::policy;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::scorer::scorerScorer;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Encoder;

#[test]
fn nothing_is_chosen_for_the_cpu_or_for_unknown_kinds() {
    assert!(policy().select(&scorerScorer(), &half_and_single(), DeviceHandle::CpuHandle).is_none());
    let encoder = ResourceRequirements::new(Encoder, Any);
    assert!(policy().select(&encoder, &half_and_single(), gpuPolicy()).is_none());
}
