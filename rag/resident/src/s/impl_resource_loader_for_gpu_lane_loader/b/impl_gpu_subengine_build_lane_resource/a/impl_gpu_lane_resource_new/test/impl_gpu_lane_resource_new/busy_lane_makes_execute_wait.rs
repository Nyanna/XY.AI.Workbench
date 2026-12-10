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
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::run_log::RunLog;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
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
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

#[test]
fn busy_lane_makes_execute_wait() {
    let mut runner = TestRunner::new(Launch::Finished);
    runner.gated = [1].into();
    let fx = buildLane(BatchLimit::Tasks(1), vec![cpu_laneLane(LaneKind::Query)], runner, false);
    let t1 = entryLane(&fx.own, 1, Some("a"), &[]);
    let t2 = entryLane(&fx.own, 2, Some("b"), &[]);
    let first = fx.own.take().unwrap();
    let first_lease = fx.lease();
    let res = fx.res.clone();
    let a = thread::spawn(move || res.execute(first, first_lease));
    wait_untilLane(|| fx.runner.entered.load(Ordering::SeqCst) == 1);
    assert!(! fx.res.has_capacity());
    assert_eq!(fx.res.idle_lanes(), 0);
    let second = fx.own.take().unwrap();
    let second_lease = fx.lease();
    let res = fx.res.clone();
    let b = thread::spawn(move || res.execute(second, second_lease));
    thread::sleep(Duration::from_millis(40));
    assert_eq!(fx.runner.runs().len(), 1);
    assert_eq!(t2.state(), StateQueue::Running);
    fx.runner.gate.open();
    a.join().unwrap();
    b.join().unwrap();
    assert_eq!(fx.runner.run_ids(), vec![vec![1], vec![2]]);
    assert_eq!(t1.state(), StateQueue::Succeeded);
    assert_eq!(t2.state(), StateQueue::Succeeded);
    assert_eq!(fx.res.idle_lanes(), 1);
}
