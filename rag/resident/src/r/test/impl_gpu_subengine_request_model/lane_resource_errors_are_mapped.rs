use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::job_subengine::JobSubengine;
use crate::h::lane_resource::GpuLaneResource;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::meta_subengine::MetaSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::noop_runner::NoopRunner;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::lane_cfg::lane_cfg;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::subengine_fn::subengine;
use std::result::Result::Err;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn lane_resource_errors_are_mapped() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    let limit = sub
        .build_lane_resource(
            lane_cfg(DeviceHandle::Gpu(0), true, BatchLimit::Tasks(0)),
            Arc::new(NoopRunner),
        );
    assert!(matches!(limit, Err(GpuError::LaneSet(LaneSetError::InvalidLimit))));
    backend.streams_before_failure.store(1, Ordering::SeqCst);
    let streams = sub
        .build_lane_resource(
            lane_cfg(DeviceHandle::Gpu(0), true, BatchLimit::Tasks(4)),
            Arc::new(NoopRunner),
        );
    assert!(matches!(streams, Err(GpuError::Backend(_))));
}
