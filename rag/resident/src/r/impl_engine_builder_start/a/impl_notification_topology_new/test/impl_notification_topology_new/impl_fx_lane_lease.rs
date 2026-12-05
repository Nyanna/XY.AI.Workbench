#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fx_lane::FxLane;
use crate::h::lane_resource::GpuLaneResource;
use crate::d::lease_resource::LeaseResource;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::res_lane::ResLane;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lease_from::lease_from;

impl FxLane {
    pub(crate) fn lease(&self) -> LeaseResource<ResLane> {
        lease_from(&self.registry)
    }
}
