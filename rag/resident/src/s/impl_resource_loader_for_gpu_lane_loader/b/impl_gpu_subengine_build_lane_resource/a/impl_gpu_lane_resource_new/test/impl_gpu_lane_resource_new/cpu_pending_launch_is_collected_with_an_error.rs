use crate::c::claim_queue::ClaimQueue;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::b::event_error::EventError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_cpu::FxCpu;
use crate::g::lane_pool::LanePool;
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
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::build_cpu::build_cpu;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
use crate::a::lock::lock;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn cpu_pending_launch_is_collected_with_an_error() {
    let runner = Arc::new(TestRunner::new(Launch::Pending));
    let fx = build_cpu(runner.clone(), Arc::new(AtomicUsize::new(0)));
    entryLane(&fx.own, 1, None, &[]);
    let claim = fx.own.take().unwrap();
    fx.res.execute(claim, fx.lease());
    let collects = lock(&runner.collects);
    assert_eq!(collects.len(), 1);
    assert_eq!(collects[0].0, vec![1]);
    assert!(collects[0].1.is_err());
    assert_eq!(fx.active.load(Ordering::SeqCst), 0);
    assert_eq!(fx.res.lanes.idle_lanes(), 1);
}
