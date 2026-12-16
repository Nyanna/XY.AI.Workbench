use crate::c::cpu_error::CpuError;
use crate::a::encoder_error::EncoderError;
use crate::a::lane_set_error::LaneSetError;
use crate::a::pool_error::PoolError;
use crate::b::subengine_error::SubengineError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for CpuError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CpuError::Subengine(e) => Some(e),
            CpuError::Encoder(e) => Some(e),
            CpuError::Pool(e) => Some(e),
            CpuError::Lane(e) => Some(e),
            _ => None,
        }
    }
}
