use crate::a::batch_limit::BatchLimit;
use crate::j::engine_work::EngineWork;
use crate::f::finished_lane::FinishedLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gate_lane::GateLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::gpu_lane_resource::GpuLaneResource;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::idle_expansion::IdleExpansion;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
use crate::c::notification_topology::NotificationTopology;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::c::shared_worker::SharedWorker;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::b::subengine_notifier::SubengineNotifier;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
use crate::i::worker_loop::WorkerLoop;
use crate::d::worker_pool::WorkerPool;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::build_lane::buildLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_lane_lane::cpu_laneLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::lane_feeds::lane_feeds;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::wait_until_lane::wait_untilLane;
use std::boxed::Box;
use std::convert::Into;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;

#[test]
fn shutdown_finishes_only_the_current_cpu_batch() {
    let mut runner = TestRunner::new(Launch::Finished);
    runner.gated = [1].into();
    let fx = buildLane(
        BatchLimit::Tasks(1),
        vec![cpu_laneLane(LaneKind::Query)],
        runner,
        false,
    );
    let first = entryLane(&fx.own, 1, Some("a"), &[]);
    let second = entryLane(&fx.own, 2, Some("a"), &[]);
    let topology = NotificationTopology::new(1, Arc::new(|| {}));
    let completion = Arc::new(GpuCompletion::new(topology.notifier(0).unwrap()));
    let worker = WorkerLoop::new(
        completion,
        Box::new(|_| panic!("no GPU batch")),
        Vec::new(),
        lane_feeds(&fx)(),
        Box::new(IdleExpansion),
    );
    let pool = WorkerPool::start(
            PoolConfig {
                min_workers: 1,
                max_workers: Some(1),
            },
            Arc::new(EngineWork {
                loops: vec![Mutex::new(worker)],
                gpu_idle: None,
            }),
        )
        .unwrap();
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
