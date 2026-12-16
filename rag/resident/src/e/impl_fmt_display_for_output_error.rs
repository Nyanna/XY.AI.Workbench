use crate::d::output_error::OutputError::Incompatible;
use crate::d::output_error::OutputError::InvalidResult;
use crate::d::output_error::OutputError::Kernel;
use crate::d::output_error::OutputError::Lane;
use crate::d::output_error::OutputError::Memory;
use crate::d::output_error::OutputError::PoolNorm;
use crate::d::output_error::OutputError::SlotTooSmall;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::access_error::AccessError;
use crate::a::d_type_d::DTypeD;
use crate::a::kernel_error::KernelError;
use crate::c::lane_error::LaneError;
use crate::d::output_error::OutputError;
use crate::a::pool_norm_error::PoolNormError;
use std::fmt;

impl Display for OutputError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Incompatible(d) => {
                write!(f, "inkompatibel: Output-Datentyp {d:?}")
            }
            Memory(e) => write!(f, "output write failed: {e}"),
            PoolNorm(e) => write!(f, "normalization failed: {e}"),
            InvalidResult(t) => write!(f, "invalid result tensor: {t}"),
            SlotTooSmall { required, available } => {
                write!(
                    f, "slot too small: {required} bytes required, {available} available"
                )
            }
            Kernel(e) => write!(f, "write kernel unavailable: {e}"),
            Lane(e) => write!(f, "lane error: {e}"),
        }
    }
}
