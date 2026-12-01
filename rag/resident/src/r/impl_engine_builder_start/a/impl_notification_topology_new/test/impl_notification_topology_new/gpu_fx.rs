use crate::a::batch_limit::BatchLimit;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fx_lane::FxLane;
use crate::e::lane::Lane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_runner::TestRunner;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::build_lane::buildLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::gpu_lane::gpu_lane;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub(crate) fn gpu_fx(
    limit: BatchLimit,
    runner: TestRunner,
) -> (FxLane, Arc<AtomicBool>, Arc<AtomicBool>) {
    let done = Arc::new(AtomicBool::new(false));
    let fail = Arc::new(AtomicBool::new(false));
    let fx = buildLane(limit, vec![gpu_lane(& done, & fail)], runner, true);
    (fx, done, fail)
}
