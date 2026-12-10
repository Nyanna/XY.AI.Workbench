use crate::a::batch_limit::BatchLimit;
use crate::c::claim_queue::ClaimQueue;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
use crate::d::lease_resource::LeaseResource;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::d::resource_registry::ResourceRegistry;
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
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::tk_::Tk;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::build_lane::buildLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_lane_lane::cpu_laneLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::lease_from::lease_from;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_execution_completes_each_entry_once() {
    let fx = buildLane(
        BatchLimit::Tasks(4),
        vec![cpu_laneLane(LaneKind::Query), cpu_laneLane(LaneKind::Insert)],
        TestRunner::new(Launch::Finished),
        false,
    );
    let tickets: Vec<Tk> = (0..60).map(|i| entryLane(&fx.own, i, Some("a"), &[2])).collect();
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let res = fx.res.clone();
            let own = fx.own.clone();
            let registry = fx.registry.clone();
            thread::spawn(move || {
                while let Some(claim) = own.take() {
                    res.execute(claim, lease_from(&registry));
                }
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    assert!(tickets.iter().all(| t | t.state() == StateQueue::Succeeded));
    let mut ids: Vec<u32> = fx.runner.run_ids().into_iter().flatten().collect();
    ids.sort_unstable();
    assert_eq!(ids, (0..60).collect::< Vec < u32 >> ());
    assert_eq!(fx.wakes.load(Ordering::SeqCst), fx.runner.runs().len());
    assert_eq!(fx.res.idle_lanes(), 2);
}
