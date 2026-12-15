use crate::a::batch_limit::BatchLimit;
use crate::b::event_error::EventError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::build_lane::buildLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gpu_lane_gpu::gpu_laneGpu;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::launch::Launch::Pending;

#[test]
fn pending_without_tracker_is_finished_inline() {
    let done = Arc::new(AtomicBool::new(true));
    let fail = Arc::new(AtomicBool::new(false));
    let fx = buildLane(
        Tasks(1),
        vec![gpu_laneGpu(& done, & fail)],
        TestRunner::new(Pending),
        false,
    );
    let t = entryLane(&fx.own, 1, Some("a"), &[]);
    fx.exec_own();
    assert_eq!(fx.runner.collects.lock().unwrap().len(), 1);
    assert!(fx.runner.collects.lock().unwrap() [0].1.is_ok());
    assert_eq!(t.state(), StateQueue::Succeeded);
    assert_eq!(fx.res.idle_lanes(), 1);
}
