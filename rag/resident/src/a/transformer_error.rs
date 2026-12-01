use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TransformerError {
    Incompatible { reason: String },
    WeightNameMismatch { name: String },
    Load { reason: String },
    EncodingFailed { reason: String },
}

#[cfg(test)]
#[path = "test/transformer_error.rs"]
mod tests;
