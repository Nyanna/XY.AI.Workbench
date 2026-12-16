use crate::a::encoder_build_error::EncoderBuildError;
use crate::a::transformer_error::TransformerError;
use crate::a::transformer_error::TransformerError::EncodingFailed;

pub(crate) fn map_model_error(e: TransformerError) -> EncoderBuildError {
    match e {
        TransformerError::Incompatible { reason } => {
            EncoderBuildError::Incompatible {
                reason,
            }
        }
        TransformerError::WeightNameMismatch { name } => {
            EncoderBuildError::WeightNameMismatch {
                name,
            }
        }
        TransformerError::Load { reason }
        | EncodingFailed { reason } => {
            EncoderBuildError::Load { reason }
        }
    }
}
