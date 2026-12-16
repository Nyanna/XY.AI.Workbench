use crate::a::encoder_build_error::EncoderBuildError;
use std::convert::Into;
use std::string::String;

pub(crate) fn incompatibleEncoder(reason: impl Into<String>) -> EncoderBuildError {
    EncoderBuildError::Incompatible {
        reason: reason.into(),
    }
}
