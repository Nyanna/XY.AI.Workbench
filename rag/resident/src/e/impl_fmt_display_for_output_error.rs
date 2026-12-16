use crate::a::access_error::AccessError;
use crate::a::d_type_d::DTypeD;
use crate::a::kernel_error::KernelError;
use crate::c::lane_error::LaneError;
use crate::d::output_error::OutputError;
use crate::a::pool_norm_error::PoolNormError;
use std::fmt;

impl fmt::Display for OutputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OutputError::Incompatible(d) => {
                write!(f, "inkompatibel: Output-Datentyp {d:?}")
            }
            OutputError::Memory(e) => write!(f, "output write failed: {e}"),
            OutputError::PoolNorm(e) => write!(f, "normalization failed: {e}"),
            OutputError::InvalidResult(t) => write!(f, "invalid result tensor: {t}"),
            OutputError::SlotTooSmall { required, available } => {
                write!(
                    f, "slot too small: {required} bytes required, {available} available"
                )
            }
            OutputError::Kernel(e) => write!(f, "write kernel unavailable: {e}"),
            OutputError::Lane(e) => write!(f, "lane error: {e}"),
        }
    }
}
