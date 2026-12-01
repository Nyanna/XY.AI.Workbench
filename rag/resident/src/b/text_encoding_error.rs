use crate::a::batch_error_batching::BatchErrorBatching;
use crate::a::normalize_error::NormalizeError;
use crate::a::encoding_error::EncodingError as SchemaError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TextEncodingError {
    NoInputTexts,
    Normalize(NormalizeError),
    Schema(SchemaError),
    Batch(BatchErrorBatching),
}

#[cfg(test)]
#[path = "test/text_encoding_error.rs"]
mod tests;
