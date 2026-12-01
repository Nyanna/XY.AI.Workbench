use crate::e::cuda_backend::CudaBackend;
use crate::b::device_state::DeviceState;
use crate::a::lock::lock;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl CudaBackend {
    pub(crate) fn state(&self, ordinal: u32) -> Result<Arc<DeviceState>, String> {
        lock(&self.devices)
            .get(&ordinal)
            .cloned()
            .ok_or_else(|| {
                format!("the primary context of device {ordinal} is not retained")
            })
    }
}
