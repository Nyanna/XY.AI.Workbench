use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use crate::a::pooling::Pooling::Mean;

pub(crate) fn pnEmbedding(norm: Normalization, dim: usize) -> PoolNorm {
    PoolNorm::new(Mean, norm, dim).unwrap()
}
