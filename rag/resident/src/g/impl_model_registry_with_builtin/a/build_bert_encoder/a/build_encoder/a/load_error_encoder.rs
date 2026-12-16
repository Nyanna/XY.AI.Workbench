use crate::a::encoder_build_error::EncoderBuildError;
use crate::a::encoder_build_error::EncoderBuildError::Load;
use std::convert::Into;
use std::string::String;

pub(crate) fn load_errorEncoder(reason: impl Into<String>) -> EncoderBuildError {
    Load {
        reason: reason.into(),
    }
}
