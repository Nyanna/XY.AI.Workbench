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
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use std::vec::Vec;

#[test]
fn faster_lane_gets_more_work() {
    let mut runner = TestRunner::new(Launch::Finished);
    runner.gated = [1].into();
    runner.sleep = vec![(LaneKind::Insert, Duration::from_millis(1))];
    let fx = buildLane(
        BatchLimit::Tasks(1),
        vec![cpu_laneLane(LaneKind::Query), cpu_laneLane(LaneKind::Insert)],
        runner,
        false,
    );
    for id in 1..=3 {
        entryLane(&fx.own, id, Some("a"), &[1]);
    }
    let claim = fx.own.take().unwrap();
    let lease = fx.lease();
    let res = fx.res.clone();
    let worker = thread::spawn(move || res.execute(claim, lease));
    wait_untilLane(|| fx.runner.entered.load(Ordering::SeqCst) == 1);
    assert_eq!(fx.res.idle_lanes(), 1);
    assert!(fx.res.has_capacity());
    fx.exec_own();
    thread::sleep(Duration::from_millis(60));
    fx.runner.gate.open();
    worker.join().unwrap();
    fx.exec_own();
    let kinds: Vec<LaneKind> = fx.runner.runs().iter().map(|r| r.kind).collect();
    assert_eq!(kinds, vec![LaneKind::Query, LaneKind::Insert, LaneKind::Insert]);
}
