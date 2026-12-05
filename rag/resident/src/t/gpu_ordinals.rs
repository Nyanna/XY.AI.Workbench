use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::t::resident_error::ResidentError;
use std::iter::Iterator;
use std::result::Result;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;

/// Ordinals of the CUDA devices; an error when the driver is missing or reports no device.
pub(crate) fn gpu_ordinals() -> Result<Vec<u32>, ResidentError> {
    let devices = CudaBackend::new()
        .devices()
        .map_err(|e| ResidentError::Device(format!("CUDA driver: {e}")))?;
    if devices.is_empty() {
        return Err(ResidentError::Device("no CUDA device found".to_string()));
    }
    Ok(devices.iter().map(|device| device.ordinal).collect())
}
