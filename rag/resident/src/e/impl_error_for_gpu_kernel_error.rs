use crate::d::gpu_kernel_error::GpuKernelError;
use std::error::Error;

impl Error for GpuKernelError {}
