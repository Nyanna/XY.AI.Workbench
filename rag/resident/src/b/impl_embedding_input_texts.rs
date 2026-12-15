use crate::a::embedding_input::EmbeddingInput;
use std::string::String;
use crate::a::embedding_input::EmbeddingInput::Many;
use crate::a::embedding_input::EmbeddingInput::One;
use std::slice::from_ref;

impl EmbeddingInput {
    pub(crate) fn texts(&self) -> &[String] {
        match self {
            One(s) => from_ref(s),
            Many(v) => v.as_slice(),
        }
    }
}
