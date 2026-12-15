use crate::a::encoder_build_error::EncoderBuildError;
use std::convert::Into;
use std::string::String;
use crate::a::encoder_build_error::EncoderBuildError::Incompatible;

pub(crate) fn incompatibleEncoder(reason: impl Into<String>) -> EncoderBuildError {
    Incompatible {
        reason: reason.into(),
    }
}
