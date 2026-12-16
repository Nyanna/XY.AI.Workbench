use crate::a::transformer_error::TransformerError;
use crate::a::transformer_error::TransformerError::EncodingFailed;
use std::convert::Into;
use std::string::String;

pub(crate) fn encoding_failed(reason: impl Into<String>) -> TransformerError {
    EncodingFailed {
        reason: reason.into(),
    }
}
