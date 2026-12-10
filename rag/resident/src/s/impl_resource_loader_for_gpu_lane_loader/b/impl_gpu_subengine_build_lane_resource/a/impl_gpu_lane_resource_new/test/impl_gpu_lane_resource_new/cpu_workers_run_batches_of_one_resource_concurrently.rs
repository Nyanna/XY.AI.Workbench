#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::barrier_runner::BarrierRunner;
use crate::c::claim_queue::ClaimQueue;
use crate::h::cpu_lane_resource::CpuLaneResource;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_cpu::FxCpu;
use crate::g::lane_pool::LanePool;
use crate::d::lease_resource::LeaseResource;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::build_cpu::build_cpu;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use std::vec::Vec;

#[test]
fn cpu_workers_run_batches_of_one_resource_concurrently() {
    let parties = 4;
    let active = Arc::new(AtomicUsize::new(0));
    let runner = Arc::new(BarrierRunner {
        parties,
        timeout: Duration::from_secs(10),
        inside: Mutex::new(0),
        all_inside: Condvar::new(),
        met: AtomicUsize::new(0),
        active: Arc::clone(&active),
        peak_active: AtomicUsize::new(0),
    });
    let fx = build_cpu(runner.clone(), Arc::clone(&active));
    let tickets: Vec<_> = (1..=parties as u32)
        .map(|i| entryLane(&fx.own, i, None, &[]))
        .collect();
    let workers: Vec<_> = (0..parties)
        .map(|_| {
            let claim = fx.own.take().unwrap();
            let lease = fx.lease();
            let res = Arc::clone(&fx.res);
            thread::spawn(move || res.execute(claim, lease))
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    assert_eq!(runner.met.load(Ordering::SeqCst), parties, "the runs did not overlap");
    assert_eq!(runner.peak_active.load(Ordering::SeqCst), parties);
    assert!(tickets.iter().all(| t | t.state() == StateQueue::Succeeded));
    assert_eq!(fx.active.load(Ordering::SeqCst), 0);
    assert_eq!(fx.res.lanes.idle_lanes(), parties);
}
