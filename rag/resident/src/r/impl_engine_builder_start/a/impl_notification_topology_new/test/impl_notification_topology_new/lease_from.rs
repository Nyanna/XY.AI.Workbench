use crate::e::init_request::InitRequest;
use crate::h::lane_resource::GpuLaneResource;
use crate::d::lease_resource::LeaseResource;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::res_lane::ResLane;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;
use std::time::Instant;

pub(crate) fn lease_from(registry: &ResourceRegistry<ResLane>) -> LeaseResource<ResLane> {
    match registry.request_init("lanes", 1, Instant::now()) {
        InitRequest::Ready(lease) => lease,
        _ => panic!("resource not ready"),
    }
}
