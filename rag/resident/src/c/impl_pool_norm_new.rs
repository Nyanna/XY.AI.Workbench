use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl PoolNorm {
    pub(crate) fn new(
        pooling: Pooling,
        normalization: Normalization,
        dim: usize,
    ) -> Result<Self, PoolNormError> {
        if pooling == Pooling::Cls {
            return Err(PoolNormError::UnsupportedPooling(format!("{pooling:?}")));
        }
        if dim == 0 {
            return Err(PoolNormError::ZeroDimension);
        }
        Ok(Self {
            pooling,
            normalization,
            dim,
        })
    }
}

#[cfg(test)]
#[path = "test/impl_pool_norm_new.rs"]
mod tests;
