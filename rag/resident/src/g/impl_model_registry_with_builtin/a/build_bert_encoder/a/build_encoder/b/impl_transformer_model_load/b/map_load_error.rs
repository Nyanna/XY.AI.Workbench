use crate::a::transformer_error::TransformerError;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::load_error_transformer::load_errorTransformer;
use crate::a::transformer_error::TransformerError::WeightNameMismatch;
use candle_core::Error::CannotFindTensor;
use candle_core::Error::Context;
use candle_core::Error::WithBacktrace;
use candle_core::Error::WithPath;
use candle_core::Error;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::string::String;
use std::string::ToString;

pub(crate) fn map_load_error(e: Error) -> TransformerError {
    match missing_tensor(&e) {
        Some(name) => {
            WeightNameMismatch {
                name,
            }
        }
        None => load_errorTransformer(e.to_string()),
    }
}

pub(crate) fn missing_tensor(e: &Error) -> Option<String> {
    match e {
        CannotFindTensor { path } => Some(path.clone()),
        Context { inner, .. }
        | WithPath { inner, .. }
        | WithBacktrace { inner, .. } => missing_tensor(inner),
        _ => None,
    }
}
