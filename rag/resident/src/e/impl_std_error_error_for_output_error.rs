use crate::d::output_error::OutputError::Kernel;
use crate::d::output_error::OutputError::Lane;
use crate::d::output_error::OutputError::Memory;
use crate::d::output_error::OutputError::PoolNorm;
use std::error::Error;
use crate::a::access_error::AccessError;
use crate::a::kernel_error::KernelError;
use crate::c::lane_error::LaneError;
use crate::d::output_error::OutputError;
use crate::a::pool_norm_error::PoolNormError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for OutputError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Memory(e) => Some(e),
            PoolNorm(e) => Some(e),
            Kernel(e) => Some(e),
            Lane(e) => Some(e),
            _ => None,
        }
    }
}
