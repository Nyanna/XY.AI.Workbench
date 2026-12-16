use crate::b::subengine_error::SubengineError;
use std::string::String;

pub(crate) fn invalid_text(e: SubengineError) -> String {
    match e {
        SubengineError::InvalidConfig(text) => text,
        other => panic!("unexpected error {other:?}"),
    }
}
