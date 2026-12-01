use crate::c::model_descriptor::ModelDescriptor;
use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use std::result::Result;

impl PoolNorm {
    fn from_descriptor(d: &ModelDescriptor) -> Result<Self, PoolNormError> {
        Self::new(d.pooling, d.normalization, d.dimension)
    }
}
