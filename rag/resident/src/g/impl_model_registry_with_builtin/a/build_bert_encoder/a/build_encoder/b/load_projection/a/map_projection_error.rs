use crate::a::encoder_build_error::EncoderBuildError;
use crate::a::projection_error::ProjectionError;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::incompatible_encoder::incompatibleEncoder;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::load_error_encoder::load_errorEncoder;
use crate::a::projection_error::ProjectionError::IncompatibleDType;
use crate::a::projection_error::ProjectionError::IncompatibleShape;
use crate::a::projection_error::ProjectionError::InputDimMismatch;
use crate::a::projection_error::ProjectionError::Load;
use std::option::Option::None;
use std::option::Option::Some;

pub(crate) fn map_projection_error(e: ProjectionError) -> EncoderBuildError {
    match e {
        ProjectionError::WeightNameMismatch { name } => {
            EncoderBuildError::WeightNameMismatch {
                name,
            }
        }
        IncompatibleShape { tensor, actual, expected } => {
            incompatibleEncoder(
                format!("Tensor {tensor} hat Shape {actual:?}, erwartet {expected:?}"),
            )
        }
        IncompatibleDType { tensor, dtype } => {
            incompatibleEncoder(
                format!("Tensor {tensor} hat nicht unterstützten Typ {dtype}"),
            )
        }
        InputDimMismatch { expected, actual } => {
            incompatibleEncoder(
                format!("Projection-Eingabedimension {actual} statt {expected}"),
            )
        }
        Load { path: Some(path), reason } => {
            load_errorEncoder(format!("{reason} ({})", path.display()))
        }
        Load { path: None, reason } => load_errorEncoder(reason),
    }
}
