use crate::a::d_type_d::DTypeD;
use crate::b::pool_norm::PoolNorm;
use crate::a::pooling::Pooling;
use crate::a::projection::Projection;
use crate::b::transformer_model::TransformerModel;
use std::option::Option;
use std::sync::Arc;

pub(crate) struct Encoder {
    pub(crate) model: Arc<TransformerModel>,
    pub(crate) projection: Option<Arc<Projection>>,
    pub(crate) pooling: Pooling,
    pub(crate) pool_norm: PoolNorm,
    pub(crate) storage_dtype: DTypeD,
}
