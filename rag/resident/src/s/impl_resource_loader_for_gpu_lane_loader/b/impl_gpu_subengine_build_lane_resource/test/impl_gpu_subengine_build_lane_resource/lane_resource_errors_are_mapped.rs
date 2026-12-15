use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::f::gpu_error::GpuError;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::job_subengine::JobSubengine;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::meta_subengine::MetaSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::noop_runner::NoopRunner;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::lane_cfg::lane_cfg;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_fn::subengine;
use std::result::Result::Err;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn lane_resource_errors_are_mapped() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    let limit = sub
        .build_lane_resource(
            lane_cfg(GpuHandle(0), true, Tasks(0)),
            Arc::new(NoopRunner),
        );
    assert!(matches!(limit, Err(GpuError::LaneSet(LaneSetError::InvalidLimit))));
    backend.streams_before_failure.store(1, SeqCst);
    let streams = sub
        .build_lane_resource(
            lane_cfg(GpuHandle(0), true, Tasks(4)),
            Arc::new(NoopRunner),
        );
    assert!(matches!(streams, Err(GpuError::Backend(_))));
}
