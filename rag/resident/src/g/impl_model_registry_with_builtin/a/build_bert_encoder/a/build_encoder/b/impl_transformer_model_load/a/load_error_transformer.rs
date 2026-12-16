use crate::a::transformer_error::TransformerError::Load;
use crate::a::transformer_error::TransformerError;
use std::convert::Into;
use std::string::String;

pub(crate) fn load_errorTransformer(reason: impl Into<String>) -> TransformerError {
    Load {
        reason: reason.into(),
    }
}
