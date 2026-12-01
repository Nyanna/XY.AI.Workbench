use crate::d::built_encoder::BuiltEncoder;
use crate::b::transformer_model::TransformerModel;
use std::sync::Arc;

impl BuiltEncoder {
    pub(crate) fn model(&self) -> &Arc<TransformerModel> {
        &self.model
    }
}
