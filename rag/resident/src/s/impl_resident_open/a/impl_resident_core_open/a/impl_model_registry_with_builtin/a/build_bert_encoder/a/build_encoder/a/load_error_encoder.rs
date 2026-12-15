use crate::a::encoder_build_error::EncoderBuildError;
use std::convert::Into;
use std::string::String;
use crate::a::encoder_build_error::EncoderBuildError::Load;

pub(crate) fn load_errorEncoder(reason: impl Into<String>) -> EncoderBuildError {
    Load {
        reason: reason.into(),
    }
}
