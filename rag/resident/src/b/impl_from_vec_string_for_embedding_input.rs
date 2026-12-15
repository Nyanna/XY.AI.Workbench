use crate::a::embedding_input::EmbeddingInput;
use std::convert::From;
use std::string::String;
use std::vec::Vec;
use crate::a::embedding_input::EmbeddingInput::Many;

impl From<Vec<String>> for EmbeddingInput {
    fn from(v: Vec<String>) -> Self {
        Many(v)
    }
}
