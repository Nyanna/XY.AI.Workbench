use crate::e::measure_error::MeasureError::Gpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::e::measure_error::MeasureError;
use std::convert::From;

impl From<GpuKernelError> for MeasureError {
    fn from(e: GpuKernelError) -> Self {
        Gpu(e)
    }
}
