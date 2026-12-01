use crate::b::transformer_model::TransformerModel;

impl TransformerModel {
    pub(crate) fn dimension(&self) -> usize {
        self.hidden
    }
}
