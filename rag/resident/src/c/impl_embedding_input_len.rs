use crate::a::embedding_input::EmbeddingInput;

impl EmbeddingInput {
    pub(crate) fn len(&self) -> usize {
        self.texts().len()
    }
}

#[cfg(test)]
#[path = "test/impl_embedding_input_len.rs"]
mod tests;
