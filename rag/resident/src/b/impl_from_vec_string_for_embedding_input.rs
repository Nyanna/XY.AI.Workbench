use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_input::EmbeddingInput::Many;
use std::convert::From;
use std::string::String;
use std::vec::Vec;

impl From<Vec<String>> for EmbeddingInput {
    fn from(v: Vec<String>) -> Self {
        Many(v)
    }
}
