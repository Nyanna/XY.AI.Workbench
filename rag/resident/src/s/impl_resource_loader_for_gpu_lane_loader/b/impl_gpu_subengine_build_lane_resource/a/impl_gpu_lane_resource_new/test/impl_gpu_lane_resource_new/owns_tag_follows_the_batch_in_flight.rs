use crate::a::batch_limit::BatchLimit;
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
fn owns_tag_follows_the_batch_in_flight() {
    let (fx, done, _) = gpu_fx(Tasks(1), TestRunner::new(Pending));
    entryLane(&fx.own, 1, Some("a"), &[]);
    fx.exec_own();
    done.store(true, SeqCst);
    let mut finished = fx.completion.clone().unwrap().poll();
    let tag = finished[0].tag;
    assert!(fx.res.owns_tag(tag));
    assert!(! fx.res.owns_tag(tag + 1_000_000));
    assert!(fx.res.on_finished(finished.remove(0)).is_ok());
    assert!(! fx.res.owns_tag(tag));
}
