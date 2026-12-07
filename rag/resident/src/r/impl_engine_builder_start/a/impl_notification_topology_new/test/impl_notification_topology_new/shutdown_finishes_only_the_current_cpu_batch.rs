use crate::a::batch_limit::BatchLimit;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
use crate::a::pool_config::PoolConfig;
use crate::c::notification_topology::NotificationTopology;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::d::worker_pool::WorkerPool;
use crate::g::gpu_completion::GpuCompletion;
use crate::i::worker_loop::WorkerLoop;
use crate::j::engine_work::EngineWork;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::build_lane::buildLane;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_lane::cpu_laneLane;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::entry_lane::entryLane;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::idle_expansion::IdleExpansion;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lane_feeds::lane_feeds;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_runner::TestRunner;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::wait_until_lane::wait_untilLane;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use std::thread;

#[test]
fn shutdown_finishes_only_the_current_cpu_batch() {
    let mut runner = TestRunner::new(Launch::Finished);
    runner.gated = [1].into();
    let fx = buildLane(BatchLimit::Tasks(1), vec![cpu_laneLane(LaneKind::Query)], runner, false);
    let first = entryLane(&fx.own, 1, Some("a"), &[]);
    let second = entryLane(&fx.own, 2, Some("a"), &[]);
    let topology = NotificationTopology::new(1, Arc::new(|| {}));
    let completion = Arc::new(GpuCompletion::new(topology.notifier(0).unwrap()));
    let worker = WorkerLoop::new(completion, Box::new(|_| panic!("no GPU batch")),
        Vec::new(), lane_feeds(&fx)(), Box::new(IdleExpansion));
    let pool = WorkerPool::start(PoolConfig { min_workers: 1, max_workers: Some(1) },
        Arc::new(EngineWork { loops: vec![Mutex::new(worker)] })).unwrap();
    wait_untilLane(|| fx.runner.entered.load(Ordering::SeqCst) == 1);
    thread::scope(|scope| {
        let shutdown = scope.spawn(|| pool.stop());
        wait_untilLane(|| pool.shared.stop.load(Ordering::SeqCst));
        assert_eq!(first.state(), StateQueue::Running);
        assert_eq!(second.state(), StateQueue::Pending);
        fx.runner.gate.open();
        shutdown.join().unwrap();
    });
    assert_eq!(first.state(), StateQueue::Succeeded);
    assert_eq!(second.state(), StateQueue::Pending);
    assert_eq!(fx.runner.entered.load(Ordering::SeqCst), 1);
    assert_eq!(fx.res.idle_lanes(), 1);
}
