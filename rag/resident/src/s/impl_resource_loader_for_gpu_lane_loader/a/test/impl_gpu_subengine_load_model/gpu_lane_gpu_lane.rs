use crate::e::cuda_backend::CudaBackend;
use crate::a::device_handle::DeviceHandle;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::a::priority::Priority;
use std::option::Option::Some;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::priority::Priority::Normal;

/// Query lane with its own stream on device 0; keep the backend alive as long as the lane.
pub(crate) fn gpu_laneGpuLane() -> (CudaBackend, Lane) {
    let backend = CudaBackend::new();
    backend
        .retain_primary_context(0)
        .unwrap_or_else(|e| panic!("CUDA device 0 is needed: {e}"));
    let stream = backend.create_stream(0, Normal).unwrap();
    let lane = Lane::new(LaneConfig::preset(Query, GpuHandle(0)), Some(stream));
    (backend, lane)
}
