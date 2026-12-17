use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;

pub(crate) fn pnPooling(p: Pooling, n: Normalization, dim: usize) -> PoolNorm {
    PoolNorm::new(p, n, dim).unwrap()
}
