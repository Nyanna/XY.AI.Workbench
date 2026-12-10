use crate::c::capability_set::CapabilitySet;
use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type::DType;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::e::gpu_config::GpuConfig;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::name::Name;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::config_fixture::configFixture;
use crate::c::fp16::fp16;
use crate::a::lock::lock;
use crate::c::operands::operands;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_fn::subengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_with::subengine_with;
use std::ops::DerefMut;

#[test]
fn compute_dtype_is_fp16_when_available_and_never_bf16() {
    let backend = MockBackendFixture::single();
    assert_eq!(subengine(& backend).compute_dtype(), DType::F16);
    let mut cfg = configFixture();
    cfg.default_dtype = DType::F32;
    assert_eq!(
        crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_with::subengine_with(& backend, cfg).compute_dtype(), DType::F32
    );
    *lock(&backend.compute_capability) = ComputeCapability {
        major: 5,
        minor: 2,
    };
    let old = subengine(&backend);
    assert!(
        ! old.detected().capabilities.contains(& crate::c::operands::operands(), & crate::c::fp16::fp16())
    );
    assert_eq!(old.compute_dtype(), DType::F32);
}
