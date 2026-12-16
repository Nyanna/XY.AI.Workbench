use crate::a::transformer_error::TransformerError;
use crate::a::transformer_error::TransformerError::Incompatible;
use std::convert::Into;
use std::string::String;

pub(crate) fn incompatibleTransformer(reason: impl Into<String>) -> TransformerError {
    Incompatible {
        reason: reason.into(),
    }
}
