use crate::a::transformer_error::TransformerError;
use std::convert::Into;
use std::string::String;
use crate::a::transformer_error::TransformerError::EncodingFailed;

pub(crate) fn encoding_failed(reason: impl Into<String>) -> TransformerError {
    EncodingFailed {
        reason: reason.into(),
    }
}
