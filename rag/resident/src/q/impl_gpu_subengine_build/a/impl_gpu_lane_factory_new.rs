use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::g::gpu_lane_factory::GpuLaneFactory;
use std::sync::Arc;

impl GpuLaneFactory {
    pub(crate) fn new(backend: Arc<dyn GpuBackendBackend>, ordinal: u32) -> Self {
        GpuLaneFactory { backend, ordinal }
    }
}
