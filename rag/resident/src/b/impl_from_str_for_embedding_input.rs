use crate::a::embedding_input::EmbeddingInput::One;
use crate::a::embedding_input::EmbeddingInput;
use std::convert::From;
use std::string::ToString;

impl From<&str> for EmbeddingInput {
    fn from(s: &str) -> Self {
        One(s.to_string())
    }
}
