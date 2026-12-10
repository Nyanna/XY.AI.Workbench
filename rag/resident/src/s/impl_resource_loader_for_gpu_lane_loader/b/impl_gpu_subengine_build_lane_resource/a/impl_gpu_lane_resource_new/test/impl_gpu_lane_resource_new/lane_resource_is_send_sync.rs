use crate::h::gpu_lane_resource::GpuLaneResource;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn lane_resource_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<GpuLaneResource<TestMetaLane, TestPayload>>();
}
