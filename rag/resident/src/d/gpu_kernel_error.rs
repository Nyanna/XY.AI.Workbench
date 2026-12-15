use crate::a::d_type_d::DTypeD;
use crate::a::kernel_error::KernelError;
use crate::c::lane_error::LaneError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GpuKernelError {
    UnsupportedDType(DTypeD),
    InvalidParams(String),
    AckBehind { required: u64, acked: u64 },
    Kernel(KernelError),
    Launch { kernel: &'static str, grid: u32, block: u32, cause: String },
    Lane(LaneError),
}
