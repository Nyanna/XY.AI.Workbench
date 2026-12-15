use crate::a::batch_limit::BatchLimit;
use crate::b::event_error::EventError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::g::gpu_completion::GpuCompletion;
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
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::Some;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::launch::Launch::Pending;

#[test]
fn pending_on_lane_without_stream_collects_with_error() {
    let fx = buildLane(
        Tasks(1),
        vec![cpu_laneLane(LaneKind::Query)],
        TestRunner::new(Pending),
        true,
    );
    let t = entryLane(&fx.own, 1, Some("a"), &[]);
    fx.exec_own();
    assert!(fx.runner.collects.lock().unwrap() [0].1.is_err());
    assert_eq!(t.state(), StateQueue::Succeeded);
    assert_eq!(fx.res.idle_lanes(), 1);
    assert_eq!(fx.completion.clone().unwrap().in_flight(), 0);
}
