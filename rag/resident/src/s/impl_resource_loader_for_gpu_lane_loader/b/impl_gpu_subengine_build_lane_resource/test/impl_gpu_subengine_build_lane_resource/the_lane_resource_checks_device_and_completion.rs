use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::f::gpu_error::GpuError;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::job_subengine::JobSubengine;
use crate::h::lane_resource_config::LaneResourceConfig;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::meta_subengine::MetaSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::noop_runner::NoopRunner;
use crate::a::priority::Priority;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::lane_cfg::lane_cfg;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_fn::subengine;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn the_lane_resource_checks_device_and_completion() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    let wrong = sub
        .build_lane_resource(
            lane_cfg(DeviceHandle::Gpu(1), true, BatchLimit::Tasks(4)),
            Arc::new(NoopRunner),
        );
    assert!(matches!(wrong, Err(GpuError::InvalidConfig(_))));
    let cpu = sub
        .build_lane_resource(
            lane_cfg(DeviceHandle::Cpu, true, BatchLimit::Tasks(4)),
            Arc::new(NoopRunner),
        );
    assert!(matches!(cpu, Err(GpuError::InvalidConfig(_))));
    let untracked = sub
        .build_lane_resource(
            lane_cfg(DeviceHandle::Gpu(0), false, BatchLimit::Tasks(4)),
            Arc::new(NoopRunner),
        );
    assert!(matches!(untracked, Err(GpuError::InvalidConfig(_))));
    assert!(lock(& backend.streams).is_empty());
}
