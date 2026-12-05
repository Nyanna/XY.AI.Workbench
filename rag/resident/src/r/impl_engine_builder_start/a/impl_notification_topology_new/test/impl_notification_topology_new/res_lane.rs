use crate::h::lane_resource::GpuLaneResource;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;

pub(crate) type ResLane = GpuLaneResource<TestMetaLane, TestPayload>;
