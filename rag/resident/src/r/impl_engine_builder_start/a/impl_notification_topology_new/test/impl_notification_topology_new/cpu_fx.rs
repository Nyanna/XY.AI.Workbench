use crate::a::batch_limit::BatchLimit;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fx_lane::FxLane;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_runner::TestRunner;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::build_lane::buildLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_lane::cpu_laneLane;

pub(crate) fn cpu_fx(limit: BatchLimit) -> FxLane {
    buildLane(
        limit,
        vec![cpu_laneLane(LaneKind::Query)],
        TestRunner::new(Launch::Finished),
        false,
    )
}
