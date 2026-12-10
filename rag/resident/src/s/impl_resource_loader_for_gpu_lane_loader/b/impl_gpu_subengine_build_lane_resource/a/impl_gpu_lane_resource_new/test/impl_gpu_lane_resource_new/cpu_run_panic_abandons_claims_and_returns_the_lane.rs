use crate::c::claim_queue::ClaimQueue;
use crate::h::cpu_lane_resource::CpuLaneResource;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_cpu::FxCpu;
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
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn cpu_run_panic_abandons_claims_and_returns_the_lane() {
    let mut runner = TestRunner::new(Launch::Finished);
    runner.panic_run = true;
    let fx = build_cpu(Arc::new(runner), Arc::new(AtomicUsize::new(0)));
    let ticket = entryLane(&fx.own, 1, None, &[]);
    let claim = fx.own.take().unwrap();
    fx.res.execute(claim, fx.lease());
    assert_eq!(ticket.state(), StateQueue::Abandoned);
    assert_eq!(fx.active.load(Ordering::SeqCst), 0);
    assert_eq!(fx.res.lanes.idle_lanes(), 1);
}
