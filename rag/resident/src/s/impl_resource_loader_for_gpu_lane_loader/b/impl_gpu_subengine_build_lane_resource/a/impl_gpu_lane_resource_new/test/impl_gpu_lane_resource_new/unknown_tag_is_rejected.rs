use crate::a::batch_limit::BatchLimit;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::c::mock_event_control::MockEventControl;
use crate::a::taken_via::TakenVia;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_fx::cpu_fx;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_lane_lane::cpu_laneLane;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::taken_via::TakenVia::Callback;

#[test]
fn unknown_tag_is_rejected() {
    let fx = cpu_fx(Tasks(1));
    let finished = FinishedLane {
        lane: cpu_laneLane(Query),
        event: Event::mock().0,
        tag: u64::MAX,
        result: Ok(()),
        via: Callback,
    };
    assert!(fx.res.on_finished(finished).is_err());
    assert!(fx.runner.collects.lock().unwrap().is_empty());
    assert_eq!(fx.wakes.load(Ordering::SeqCst), 0);
}
