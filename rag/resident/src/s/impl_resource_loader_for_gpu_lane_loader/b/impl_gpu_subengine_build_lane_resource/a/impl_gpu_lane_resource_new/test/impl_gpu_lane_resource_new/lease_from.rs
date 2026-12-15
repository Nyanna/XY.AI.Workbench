use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::res_lane::ResLane;
use crate::d::resource_registry::ResourceRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use std::time::Instant;
use crate::e::init_request::InitRequest::Ready;

pub(crate) fn lease_from(registry: &ResourceRegistry<ResLane>) -> LeaseResource<ResLane> {
    match registry.request_init("lanes", 1, Instant::now()) {
        Ready(lease) => lease,
        _ => panic!("resource not ready"),
    }
}
