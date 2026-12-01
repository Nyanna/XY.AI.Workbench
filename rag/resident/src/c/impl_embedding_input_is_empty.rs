use crate::a::embedding_input::EmbeddingInput;

impl EmbeddingInput {
    pub(crate) fn is_empty(&self) -> bool {
        self.texts().is_empty()
    }
}
