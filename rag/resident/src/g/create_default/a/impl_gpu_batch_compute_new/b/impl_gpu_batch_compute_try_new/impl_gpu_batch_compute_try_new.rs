use crate::a::compute_capability::ComputeCapability;
use crate::a::compute_error::ComputeError;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::b::target_env_error::TargetEnvError;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::jit_target_for::jit_target_for;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::g::create_default::a::impl_gpu_batch_compute_new::a::unavailable_batch::unavailableBatch;
use candle_core::CudaDevice;
use candle_core::Device;
use std::convert::TryFrom;
use std::result::Result::Ok;
use std::result::Result;

impl GpuBatchCompute {
    pub(crate) fn try_new() -> Result<Self, ComputeError> {
            let cuda = CudaDevice::new_with_stream(0).map_err(unavailableBatch)?;
            if let Ok((major, minor)) = cuda.cuda_stream().context().compute_capability()
            {
                let cc = ComputeCapability::new(
                    u32::try_from(major).unwrap_or(0),
                    u32::try_from(minor).unwrap_or(0),
                );
                jit_target_for(cc).map_err(unavailableBatch)?;
            }
            let this = Self {
                device: Device::Cuda(cuda),
                source: library_kernel_source(),
            };
            this.init_test()?;
            Ok(this)
        }
}
