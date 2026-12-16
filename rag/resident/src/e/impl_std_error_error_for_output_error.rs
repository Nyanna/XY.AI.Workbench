use crate::a::access_error::AccessError;
use crate::a::kernel_error::KernelError;
use crate::c::lane_error::LaneError;
use crate::d::output_error::OutputError;
use crate::a::pool_norm_error::PoolNormError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for OutputError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            OutputError::Memory(e) => Some(e),
            OutputError::PoolNorm(e) => Some(e),
            OutputError::Kernel(e) => Some(e),
            OutputError::Lane(e) => Some(e),
            _ => None,
        }
    }
}
