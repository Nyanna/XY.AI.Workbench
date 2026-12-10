use crate::c::claim_queue::ClaimQueue;
use crate::h::cpu_lane_resource::CpuLaneResource;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_cpu::FxCpu;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gate_lane::GateLane;
use crate::g::lane_pool::LanePool;
use crate::a::launch::Launch;
use crate::d::lease_resource::LeaseResource;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::build_cpu::build_cpu;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::wait_until_lane::wait_untilLane;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::Into;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use std::vec::Vec;

#[test]
fn no_cpu_worker_waits_for_a_lane() {
    let mut runner = TestRunner::new(Launch::Finished);
    runner.gated = [1, 2, 3].into();
    let runner = Arc::new(runner);
    let fx = build_cpu(runner.clone(), Arc::new(AtomicUsize::new(0)));
    let tickets: Vec<_> = (1..=4).map(|i| entryLane(&fx.own, i, None, &[])).collect();
    let blocked: Vec<_> = (0..3)
        .map(|_| {
            let claim = fx.own.take().unwrap();
            let lease = fx.lease();
            let res = Arc::clone(&fx.res);
            thread::spawn(move || res.execute(claim, lease))
        })
        .collect();
    wait_untilLane(|| runner.entered.load(Ordering::SeqCst) == 3);
    assert!(fx.res.has_capacity());
    assert_eq!(fx.active.load(Ordering::SeqCst), 3);
    let (done, finished) = mpsc::channel();
    let claim = fx.own.take().unwrap();
    let lease = fx.lease();
    let res = Arc::clone(&fx.res);
    let free = thread::spawn(move || {
        res.execute(claim, lease);
        done.send(()).unwrap();
    });
    assert!(
        finished.recv_timeout(Duration::from_secs(10)).is_ok(),
        "a worker waited for a lane"
    );
    assert_eq!(tickets[3].state(), StateQueue::Succeeded);
    runner.gate.open();
    for worker in blocked {
        worker.join().unwrap();
    }
    free.join().unwrap();
    assert!(tickets.iter().all(| t | t.state() == StateQueue::Succeeded));
    assert_eq!(fx.active.load(Ordering::SeqCst), 0);
    assert_eq!(fx.res.lanes.idle_lanes(), 4);
}
