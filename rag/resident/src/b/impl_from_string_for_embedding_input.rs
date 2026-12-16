use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_input::EmbeddingInput::One;
use std::convert::From;
use std::string::String;

impl From<String> for EmbeddingInput {
    fn from(s: String) -> Self {
        One(s)
    }
}
