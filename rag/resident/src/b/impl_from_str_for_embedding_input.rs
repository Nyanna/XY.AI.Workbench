use crate::a::embedding_input::EmbeddingInput;
use std::convert::From;
use std::string::ToString;
use crate::a::embedding_input::EmbeddingInput::One;

impl From<&str> for EmbeddingInput {
    fn from(s: &str) -> Self {
        One(s.to_string())
    }
}
