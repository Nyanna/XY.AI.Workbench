use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EncodingError {
    InvalidSchema { reason: String },
    Tokenize { cause: String },
}

#[cfg(test)]
#[path = "test/encoding_error.rs"]
mod tests;
