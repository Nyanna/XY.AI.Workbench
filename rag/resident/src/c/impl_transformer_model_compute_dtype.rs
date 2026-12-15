use crate::a::d_type_d::DTypeD;
use crate::b::transformer_model::TransformerModel;

impl TransformerModel {
    pub(crate) fn compute_dtype(&self) -> DTypeD {
        self.dtype
    }
}
