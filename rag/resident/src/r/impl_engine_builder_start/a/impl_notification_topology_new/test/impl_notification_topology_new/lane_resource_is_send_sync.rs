use crate::h::lane_resource::GpuLaneResource;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn lane_resource_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<GpuLaneResource<TestMetaLane, TestPayload>>();
}
