use crate::d::output_error::OutputError;
use crate::a::pool_norm_error::PoolNormError;
use std::convert::From;
use crate::d::output_error::OutputError::PoolNorm;

impl From<PoolNormError> for OutputError {
    fn from(e: PoolNormError) -> Self {
        PoolNorm(e)
    }
}
