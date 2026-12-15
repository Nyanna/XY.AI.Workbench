use crate::a::batch_limit::BatchLimit;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::a::launch::Launch;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gpu_fx::gpu_fx;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::launch::Launch::Pending;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn abort_in_flight_abandons_claims_and_releases_leases() {
    let (fx, done, _) = gpu_fx(Tasks(2), TestRunner::new(Pending));
    let t1 = entryLane(&fx.own, 1, Some("a"), &[]);
    let t2 = entryLane(&fx.own, 2, Some("a"), &[]);
    fx.exec_own();
    assert_eq!(t1.state(), StateQueue::Running);
    let holders = Arc::strong_count(&fx.res);
    done.store(true, SeqCst);
    let mut finished = fx.completion.clone().unwrap().drain();
    let tasks = fx.res.abort_in_flight(finished.remove(0)).ok().unwrap();
    assert_eq!(tasks.len(), 2);
    assert_eq!(Arc::strong_count(& fx.res), holders - 1);
    assert_eq!(t1.state(), StateQueue::Abandoned);
    assert_eq!(t2.state(), StateQueue::Abandoned);
    assert!(fx.completion.clone().unwrap().poll().is_empty());
    assert!(fx.runner.collects.lock().unwrap().is_empty());
}
