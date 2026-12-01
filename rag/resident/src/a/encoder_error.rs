use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EncoderError {
    Incompatible { what: &'static str, expected: String, actual: String },
    Device(String),
    Memory(String),
    Processing(String),
}

#[cfg(test)]
#[path = "test/encoder_error.rs"]
mod tests;
