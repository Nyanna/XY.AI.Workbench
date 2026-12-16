use crate::d::gpu_kernel_error::GpuKernelError::AckBehind;
use crate::d::gpu_kernel_error::GpuKernelError::InvalidParams;
use crate::d::gpu_kernel_error::GpuKernelError::Kernel;
use crate::d::gpu_kernel_error::GpuKernelError::Lane;
use crate::d::gpu_kernel_error::GpuKernelError::Launch;
use crate::d::gpu_kernel_error::GpuKernelError::UnsupportedDType;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::d_type_d::DTypeD;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::a::kernel_error::KernelError;
use crate::c::lane_error::LaneError;
use std::fmt;

impl Display for GpuKernelError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            UnsupportedDType(d) => {
                write!(f, "unsupported document dtype for gpu scoring: {d:?}")
            }
            InvalidParams(m) => {
                write!(f, "invalid kernel parameters: {m}")
            }
            AckBehind { required, acked } => {
                write!(
                    f,
                    "previous batch not acknowledged: required {required}, acked {acked}"
                )
            }
            Kernel(e) => write!(f, "kernel unavailable: {e}"),
            Launch { kernel, grid, block, cause } => {
                write!(
                    f, "launch of {kernel} failed (grid {grid}, block {block}): {cause}"
                )
            }
            Lane(e) => {
                write!(f, "recording completion event failed: {e}")
            }
        }
    }
}
