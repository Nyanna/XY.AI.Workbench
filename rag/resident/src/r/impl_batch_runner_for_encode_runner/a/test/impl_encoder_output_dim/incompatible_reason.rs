use crate::a::encoder_build_error::EncoderBuildError;
use crate::a::encoder_build_error::EncoderBuildError::Incompatible;
use std::string::String;

pub(crate) fn incompatible_reason(e: EncoderBuildError) -> String {
    match e {
        Incompatible { reason } => reason,
        other => panic!("expected Incompatible, got {other:?}"),
    }
}
