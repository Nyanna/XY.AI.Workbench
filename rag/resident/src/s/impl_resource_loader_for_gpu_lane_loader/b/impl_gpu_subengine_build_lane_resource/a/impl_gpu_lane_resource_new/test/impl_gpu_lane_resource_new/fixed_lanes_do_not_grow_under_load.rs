use crate::a::batch_limit::BatchLimit;
use crate::c::claim_queue::ClaimQueue;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gate_lane::GateLane;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
use crate::d::lease_resource::LeaseResource;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::build_lane::buildLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_lane_lane::cpu_laneLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::wait_until_lane::wait_untilLane;
use std::clone::Clone;
use std::convert::Into;
use std::iter::Iterator;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use std::vec::Vec;

#[test]
fn fixed_lanes_do_not_grow_under_load() {
    let mut runner = TestRunner::new(Launch::Finished);
    runner.gated = [1, 2, 3].into();
    let lanes = vec![cpu_laneLane(LaneKind::Query), cpu_laneLane(LaneKind::Query)];
    let fx = buildLane(BatchLimit::Tasks(1), lanes, runner, false);
    for i in 1..=3 {
        entryLane(&fx.own, i, None, &[]);
    }
    let workers: Vec<_> = (0..3)
        .map(|_| {
            let claim = fx.own.take().unwrap();
            let lease = fx.lease();
            let res = Arc::clone(&fx.res);
            thread::spawn(move || res.execute(claim, lease))
        })
        .collect();
    wait_untilLane(|| fx.runner.entered.load(Ordering::SeqCst) == 2);
    thread::sleep(Duration::from_millis(40));
    assert_eq!(fx.runner.entered.load(Ordering::SeqCst), 2);
    assert!(! fx.res.has_capacity());
    assert_eq!(fx.res.lane_count(), 2);
    assert_eq!(fx.res.idle_lanes(), 0);
    fx.runner.gate.open();
    for worker in workers {
        worker.join().unwrap();
    }
    assert_eq!(fx.runner.entered.load(Ordering::SeqCst), 3);
    assert_eq!(fx.res.lane_count(), 2);
    assert_eq!(fx.res.idle_lanes(), 2);
}
