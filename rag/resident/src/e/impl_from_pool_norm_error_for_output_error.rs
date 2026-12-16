use crate::d::output_error::OutputError::PoolNorm;
use crate::d::output_error::OutputError;
use crate::a::pool_norm_error::PoolNormError;
use std::convert::From;

impl From<PoolNormError> for OutputError {
    fn from(e: PoolNormError) -> Self {
        PoolNorm(e)
    }
}
