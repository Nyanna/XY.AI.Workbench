use crate::d::gpu_kernel_error::GpuKernelError;
use crate::e::measure_error::MeasureError;
use std::convert::From;
use crate::e::measure_error::MeasureError::Gpu;

impl From<GpuKernelError> for MeasureError {
    fn from(e: GpuKernelError) -> Self {
        Gpu(e)
    }
}
