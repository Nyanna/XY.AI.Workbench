use crate::c::gpu_kernel::GpuKernel;
use crate::a::kernel_error::KernelError;
use std::result::Result;
use std::sync::Arc;

pub(crate) type BuildResult = Result<Arc<GpuKernel>, KernelError>;
