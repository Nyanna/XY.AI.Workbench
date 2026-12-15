use crate::a::batch_limit::BatchLimit;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::a::launch::Launch;
use crate::d::queue::Queue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gpu_fx::gpu_fx;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::launch::Launch::Pending;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn failed_event_reaches_collect() {
    let (fx, _, fail) = gpu_fx(Tasks(1), TestRunner::new(Pending));
    entryLane(&fx.own, 1, Some("a"), &[]);
    fx.exec_own();
    fail.store(true, SeqCst);
    let mut finished = fx.completion.clone().unwrap().poll();
    assert_eq!(finished.len(), 1);
    assert!(fx.res.on_finished(finished.remove(0)).is_ok());
    assert!(fx.runner.collects.lock().unwrap() [0].1.is_err());
    assert_eq!(fx.res.idle_lanes(), 1);
}
