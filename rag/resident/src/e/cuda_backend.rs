use crate::d::device_regions::DeviceRegions;
use crate::b::device_state::DeviceState;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

/// CUDA implementation of `GpuBackend`. Send + Sync.
pub(crate) struct CudaBackend {
    pub(crate) devices: Mutex<HashMap<u32, Arc<DeviceState>>>,
    pub(crate) regions: DeviceRegions,
}

#[cfg(test)]
#[path = "test/cuda_backend.rs"]
mod tests;
