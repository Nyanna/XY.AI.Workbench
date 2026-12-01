use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EncoderBuildError {
    Incompatible { reason: String },
    Load { reason: String },
    WeightNameMismatch { name: String },
}

#[cfg(test)]
#[path = "test/encoder_build_error.rs"]
mod tests;
