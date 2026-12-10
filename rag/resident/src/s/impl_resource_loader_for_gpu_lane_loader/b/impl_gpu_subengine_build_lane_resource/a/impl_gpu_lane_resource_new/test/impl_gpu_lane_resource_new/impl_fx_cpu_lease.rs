use crate::h::cpu_lane_resource::CpuLaneResource;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_cpu::FxCpu;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::res_cpu::ResCpu;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use std::time::Instant;

impl FxCpu {
    pub(crate) fn lease(&self) -> LeaseResource<ResCpu> {
        match self.registry.request_init("lanes", 1, Instant::now()) {
            InitRequest::Ready(lease) => lease,
            _ => panic!("resource not ready"),
        }
    }
}
