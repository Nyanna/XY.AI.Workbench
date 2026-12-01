use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::c::device_region::DeviceRegion;
use crate::b::device_state::DeviceState;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

impl CudaBackend {
    /// Touches no device; the driver is initialised by `devices`.
    pub(crate) fn new() -> CudaBackend {
        CudaBackend {
            devices: Mutex::new(HashMap::new()),
            regions: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}
