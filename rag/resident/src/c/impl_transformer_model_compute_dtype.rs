use crate::a::d_type::DType;
use crate::b::transformer_model::TransformerModel;

impl TransformerModel {
    pub(crate) fn compute_dtype(&self) -> DType {
        self.dtype
    }
}
