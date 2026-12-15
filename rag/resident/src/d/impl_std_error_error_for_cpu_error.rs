use crate::c::cpu_error::CpuError;
use crate::a::encoder_error::EncoderError;
use crate::a::lane_set_error::LaneSetError;
use crate::a::pool_error::PoolError;
use crate::b::subengine_error::SubengineError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::c::cpu_error::CpuError::Encoder;
use crate::c::cpu_error::CpuError::Lane;
use crate::c::cpu_error::CpuError::Pool;
use crate::c::cpu_error::CpuError::Subengine;
use std::error::Error;

impl Error for CpuError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Subengine(e) => Some(e),
            Encoder(e) => Some(e),
            Pool(e) => Some(e),
            Lane(e) => Some(e),
            _ => None,
        }
    }
}
