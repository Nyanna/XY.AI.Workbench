use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::f::path_policy::PathPolicy;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::gpu_policy::gpuPolicy;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::half_and_single::half_and_single;
use crate::q::impl_gpu_subengine_build::a::impl_fp16_first_policy_new::tests::scorer::scorerScorer;
use std::convert::From;
use std::string::ToString;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;
use std::collections::HashMap;

#[test]
fn the_kernel_name_comes_from_the_map() {
    let names = HashMap::from([
        (Scorer, "other_kernel".to_string()),
        (Encoder, "encode".to_string()),
    ]);
    let policy = Fp16FirstPolicy::new(DTypeD::F16, names);
    let path = policy.select(&scorerScorer(), &half_and_single(), gpuPolicy()).unwrap();
    assert_eq!(path.kernel, "other_kernel");
    let encoder = ResourceRequirements::new(Encoder, Any);
    assert_eq!(policy.select(&encoder, &half_and_single(), gpuPolicy()).unwrap().kernel, "encode");
}
