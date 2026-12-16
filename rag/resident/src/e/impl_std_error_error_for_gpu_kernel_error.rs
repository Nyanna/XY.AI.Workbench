use std::error::Error;
use crate::d::gpu_kernel_error::GpuKernelError;

impl Error for GpuKernelError {}
