use crate::a::d_type_d::DTypeD;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::a::kernel_error::KernelError;
use crate::c::lane_error::LaneError;
use std::fmt;

impl fmt::Display for GpuKernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GpuKernelError::UnsupportedDType(d) => {
                write!(f, "unsupported document dtype for gpu scoring: {d:?}")
            }
            GpuKernelError::InvalidParams(m) => {
                write!(f, "invalid kernel parameters: {m}")
            }
            GpuKernelError::AckBehind { required, acked } => {
                write!(
                    f,
                    "previous batch not acknowledged: required {required}, acked {acked}"
                )
            }
            GpuKernelError::Kernel(e) => write!(f, "kernel unavailable: {e}"),
            GpuKernelError::Launch { kernel, grid, block, cause } => {
                write!(
                    f, "launch of {kernel} failed (grid {grid}, block {block}): {cause}"
                )
            }
            GpuKernelError::Lane(e) => {
                write!(f, "recording completion event failed: {e}")
            }
        }
    }
}
