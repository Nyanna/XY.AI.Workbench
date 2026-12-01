use crate::f::gpu_backend_backend::GpuBackendBackend;
use std::sync::Arc;

/// Creates lanes that always own a stream of the device.
pub(crate) struct GpuLaneFactory {
    pub(crate) backend: Arc<dyn GpuBackendBackend>,
    pub(crate) ordinal: u32,
}
