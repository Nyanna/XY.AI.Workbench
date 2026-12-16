use crate::a::encoder_build_error::EncoderBuildError;
use std::string::String;

pub(crate) fn incompatible_reason(e: EncoderBuildError) -> String {
    match e {
        EncoderBuildError::Incompatible { reason } => reason,
        other => panic!("expected Incompatible, got {other:?}"),
    }
}
