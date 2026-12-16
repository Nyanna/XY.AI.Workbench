use crate::a::embedding_input::EmbeddingInput;
use std::convert::From;
use std::string::ToString;

impl From<&str> for EmbeddingInput {
    fn from(s: &str) -> Self {
        EmbeddingInput::One(s.to_string())
    }
}
