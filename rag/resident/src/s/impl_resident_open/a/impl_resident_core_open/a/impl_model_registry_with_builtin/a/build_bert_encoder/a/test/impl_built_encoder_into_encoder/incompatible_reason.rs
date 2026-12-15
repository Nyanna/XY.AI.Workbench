use crate::a::encoder_build_error::EncoderBuildError;
use std::string::String;
use crate::a::encoder_build_error::EncoderBuildError::Incompatible;

pub(crate) fn incompatible_reason(e: EncoderBuildError) -> String {
    match e {
        Incompatible { reason } => reason,
        other => panic!("expected Incompatible, got {other:?}"),
    }
}
