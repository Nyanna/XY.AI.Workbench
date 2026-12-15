use crate::a::embedding_input::EmbeddingInput;
use std::slice::from_ref;
use std::string::String;

impl EmbeddingInput {
    pub(crate) fn texts(&self) -> &[String] {
        match self {
            One(s) => from_ref(s),
            Many(v) => v.as_slice(),
        }
    }
}
