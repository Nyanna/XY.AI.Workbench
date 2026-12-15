use crate::a::projection_error::ProjectionError;
use std::convert::Into;
use std::option::Option::None;
use std::string::String;
use crate::a::projection_error::ProjectionError::Load;

pub(crate) fn load_errorProjection(reason: impl Into<String>) -> ProjectionError {
    Load {
        path: None,
        reason: reason.into(),
    }
}
