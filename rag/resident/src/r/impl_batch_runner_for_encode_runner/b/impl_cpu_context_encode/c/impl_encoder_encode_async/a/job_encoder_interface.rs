use crate::a::d_type_d::DTypeD;
use crate::b::pool_norm::PoolNorm;
use crate::a::projection::Projection;
use crate::d::tensor_ref::TensorRef;
use crate::b::transformer_model::TransformerModel;
use std::option::Option;
use std::sync::Arc;

pub(crate) struct JobEncoderInterface {
    pub(crate) model: Arc<TransformerModel>,
    pub(crate) projection: Option<Arc<Projection>>,
    pub(crate) pool_norm: PoolNorm,
    pub(crate) dtype: DTypeD,
    pub(crate) input: TensorRef,
    pub(crate) output: TensorRef,
    pub(crate) rows: usize,
    pub(crate) seq_len: usize,
}
