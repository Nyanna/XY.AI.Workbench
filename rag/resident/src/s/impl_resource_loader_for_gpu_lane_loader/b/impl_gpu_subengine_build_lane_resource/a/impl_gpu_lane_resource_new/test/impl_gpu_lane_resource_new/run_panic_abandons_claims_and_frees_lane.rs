use crate::a::batch_limit::BatchLimit;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::build_lane::buildLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_lane_lane::cpu_laneLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::launch::Launch::Finished;

#[test]
fn run_panic_abandons_claims_and_frees_lane() {
    let mut runner = TestRunner::new(Finished);
    runner.panic_run = true;
    let fx = buildLane(Tasks(2), vec![cpu_laneLane(LaneKind::Query)], runner, false);
    let t1 = entryLane(&fx.own, 1, Some("a"), &[]);
    let t2 = entryLane(&fx.own, 2, Some("a"), &[]);
    fx.exec_own();
    assert_eq!(t1.state(), StateQueue::Abandoned);
    assert_eq!(t2.state(), StateQueue::Abandoned);
    assert_eq!(fx.res.idle_lanes(), 1);
    assert_eq!(fx.wakes.load(Ordering::SeqCst), 1);
}
