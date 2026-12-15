use crate::a::batch_limit::BatchLimit;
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
use std::sync::atomic::Ordering;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::launch::Launch::Pending;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn collect_panic_abandons_claims_and_frees_lane() {
    let mut runner = TestRunner::new(Pending);
    runner.panic_collect = true;
    let (fx, done, _) = gpu_fx(Tasks(1), runner);
    let t = entryLane(&fx.own, 1, Some("a"), &[]);
    fx.exec_own();
    done.store(true, SeqCst);
    let mut finished = fx.completion.clone().unwrap().poll();
    assert!(fx.res.on_finished(finished.remove(0)).is_ok());
    assert_eq!(t.state(), StateQueue::Abandoned);
    assert_eq!(fx.res.idle_lanes(), 1);
}
