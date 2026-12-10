use crate::a::transformer_error::TransformerError;
use std::convert::Into;
use std::string::String;

pub(crate) fn encoding_failed(reason: impl Into<String>) -> TransformerError {
    TransformerError::EncodingFailed {
        reason: reason.into(),
    }
}
