use crate::a::embedding_input::EmbeddingInput;
use std::string::String;

impl EmbeddingInput {
    pub(crate) fn texts(&self) -> &[String] {
        match self {
            EmbeddingInput::One(s) => std::slice::from_ref(s),
            EmbeddingInput::Many(v) => v.as_slice(),
        }
    }
}
