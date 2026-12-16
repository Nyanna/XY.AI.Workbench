use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::Device;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

/// Ordinals of the CUDA devices; an error when the driver is missing or reports no device.
pub(crate) fn gpu_ordinals() -> Result<Vec<u32>, ResidentError> {
    let devices = CudaBackend::new()
        .devices()
        .map_err(|e| Device(format!("CUDA driver: {e}")))?;
    if devices.is_empty() {
        return Err(Device("no CUDA device found".to_string()));
    }
    Ok(devices.iter().map(|device| device.ordinal).collect())
}
