use crate::c::claim_queue::ClaimQueue;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fx_lane::FxLane;
use crate::h::lane_resource::GpuLaneResource;
use crate::d::lease_resource::LeaseResource;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::q_lane::QLane;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;

impl FxLane {
    pub(crate) fn exec(&self, queue: &QLane) {
        let claim = queue.take().expect("queue is empty");
        self.res.execute(claim, self.lease());
    }
}
