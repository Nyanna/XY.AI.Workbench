use crate::b::subengine_error::SubengineError;
use crate::b::subengine_error::SubengineError::InvalidConfig;
use std::string::String;

pub(crate) fn invalid_text(e: SubengineError) -> String {
    match e {
        InvalidConfig(text) => text,
        other => panic!("unexpected error {other:?}"),
    }
}
