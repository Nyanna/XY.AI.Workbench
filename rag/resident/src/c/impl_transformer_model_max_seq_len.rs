use crate::b::transformer_model::TransformerModel;

impl TransformerModel {
    pub(crate) fn max_seq_len(&self) -> usize {
        self.max_seq_len
    }
}
