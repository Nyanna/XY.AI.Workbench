use crate::b::backend_error_memory::BackendErrorMemory;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::a::lock::lock;
use crate::c::unavailable_gpu::unavailableGpu;
use candle_core::CudaDevice;
use std::clone::Clone;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl GpuBackendGpu {
    pub(crate) fn candle_device(&self) -> Result<CudaDevice, BackendErrorMemory> {
        let mut cached = lock(&self.candle);
        if let Some(device) = cached.as_ref() {
            return Ok(device.clone());
        }
        let ordinal = self.ordinal;
        let device = match catch_unwind(
            AssertUnwindSafe(|| CudaDevice::new_with_stream(ordinal)),
        ) {
            Ok(Ok(device)) => device,
            Ok(Err(e)) => return Err(unavailableGpu(e.to_string())),
            Err(_) => return Err(unavailableGpu("library device could not be created")),
        };
        *cached = Some(device.clone());
        Ok(device)
    }
}
