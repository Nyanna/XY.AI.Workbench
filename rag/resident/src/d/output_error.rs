use crate::a::access_error::AccessError;
use crate::a::d_type_d::DTypeD;
use crate::a::kernel_error::KernelError;
use crate::c::lane_error::LaneError;
use crate::a::pool_norm_error::PoolNormError;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum OutputError {
    Incompatible(DTypeD),
    Memory(AccessError),
    PoolNorm(PoolNormError),
    InvalidResult(String),
    SlotTooSmall { required: u64, available: u64 },
    Kernel(KernelError),
    Lane(LaneError),
}

#[cfg(test)]
#[path = "test/output_error.rs"]
mod tests;
