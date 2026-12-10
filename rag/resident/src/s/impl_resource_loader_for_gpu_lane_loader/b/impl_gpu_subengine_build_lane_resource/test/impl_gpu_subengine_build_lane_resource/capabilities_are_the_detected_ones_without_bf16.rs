use crate::c::capability_set::CapabilitySet;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::name::Name;
use crate::a::priority::Priority;
use crate::a::queue_kind::QueueKind;
use crate::f::subengine::Subengine;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
use crate::c::int8_dp4a::int8_dp4a;
use crate::a::lock::lock;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_fn::subengine;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;

#[test]
fn capabilities_are_the_detected_ones_without_bf16() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    let detected = sub.detected().capabilities.clone();
    assert!(detected.contains(& crate::c::operands::operands(), & crate::c::fp16::fp16()));
    assert!(detected.contains(& crate::c::operands::operands(), & crate::c::fp32::fp32()));
    assert!(detected.contains(& crate::c::scoring_fn::scoring(), & crate::c::int8_dp4a::int8_dp4a()));
    assert!(
        detected.iter().all(| (_, v) | ! v.as_str().to_lowercase().contains("bf16"))
    );
    let reported = sub.capabilities();
    assert!(reported.iter().any(| (q, _) | * q == QueueKind::Gpu));
    for (_, caps) in &reported {
        assert!(caps.is_within(& detected));
    }
    assert!(lock(& backend.streams).is_empty());
}
