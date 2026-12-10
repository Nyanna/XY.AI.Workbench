use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
use crate::b::load_report::LoadReport;
use crate::c::load_reporting::LoadReporting;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::build_lane::buildLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_lane_lane::cpu_laneLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
use std::option::Option::Some;
use std::time::Duration;

#[test]
fn report_tracks_capacity_and_throughput() {
    let mut runner = TestRunner::new(Launch::Finished);
    runner.sleep = vec![(LaneKind::Query, Duration::from_millis(5))];
    let fx = buildLane(BatchLimit::Tasks(1), vec![cpu_laneLane(LaneKind::Query)], runner, false);
    let before = fx.res.report();
    assert_eq!(before.throughput, 0.0);
    assert_eq!(before.capacity, 1);
    assert_eq!(before.kind, ResourceKind::Encoder);
    assert_eq!(before.device, DeviceHandle::Cpu);
    entryLane(&fx.own, 1, Some("a"), &[4]);
    fx.exec_own();
    let after = fx.res.report();
    assert!(after.throughput.is_finite() && after.throughput > 0.0);
    assert_eq!(after.capacity, 1);
}
