use crate::b::subengine_error::SubengineError;
use std::string::String;
use crate::b::subengine_error::SubengineError::InvalidConfig;

pub(crate) fn invalid_text(e: SubengineError) -> String {
    match e {
        InvalidConfig(text) => text,
        other => panic!("unexpected error {other:?}"),
    }
}
