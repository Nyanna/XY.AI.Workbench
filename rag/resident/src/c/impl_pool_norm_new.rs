use crate::a::pool_norm_error::PoolNormError::UnsupportedPooling;
use crate::a::pool_norm_error::PoolNormError::ZeroDimension;
use crate::a::pooling::Pooling::Cls;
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
        if pooling == Cls {
            return Err(UnsupportedPooling(format!("{pooling:?}")));
        }
        if dim == 0 {
            return Err(ZeroDimension);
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
