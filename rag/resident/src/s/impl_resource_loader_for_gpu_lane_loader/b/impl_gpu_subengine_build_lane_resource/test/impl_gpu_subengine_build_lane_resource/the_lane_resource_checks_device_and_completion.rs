use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::f::gpu_error::GpuError;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::job_subengine::JobSubengine;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::meta_subengine::MetaSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::noop_runner::NoopRunner;
use crate::a::priority::Priority;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::lane_cfg::lane_cfg;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_fn::subengine;
use std::result::Result::Err;
use std::sync::Arc;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;

#[test]
fn the_lane_resource_checks_device_and_completion() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    let wrong = sub
        .build_lane_resource(
            lane_cfg(GpuHandle(1), true, Tasks(4)),
            Arc::new(NoopRunner),
        );
    assert!(matches!(wrong, Err(GpuError::InvalidConfig(_))));
    let cpu = sub
        .build_lane_resource(
            lane_cfg(CpuHandle, true, Tasks(4)),
            Arc::new(NoopRunner),
        );
    assert!(matches!(cpu, Err(GpuError::InvalidConfig(_))));
    let untracked = sub
        .build_lane_resource(
            lane_cfg(GpuHandle(0), false, Tasks(4)),
            Arc::new(NoopRunner),
        );
    assert!(matches!(untracked, Err(GpuError::InvalidConfig(_))));
    assert!(lock(& backend.streams).is_empty());
}
