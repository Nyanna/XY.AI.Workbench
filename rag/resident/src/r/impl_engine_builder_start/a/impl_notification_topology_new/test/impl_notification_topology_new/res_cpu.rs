use crate::h::cpu_lane_resource::CpuLaneResource;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;

pub(crate) type ResCpu = CpuLaneResource<TestMetaLane, TestPayload>;
