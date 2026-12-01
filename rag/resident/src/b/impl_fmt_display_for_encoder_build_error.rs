use crate::a::encoder_build_error::EncoderBuildError;
use std::fmt;

impl fmt::Display for EncoderBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EncoderBuildError::Incompatible { reason } => {
                write!(f, "inkompatibel: {reason}")
            }
            EncoderBuildError::Load { reason } => write!(f, "Load-Error: {reason}"),
            EncoderBuildError::WeightNameMismatch { name } => {
                write!(f, "Gewichtsname passt nicht: {name}")
            }
        }
    }
}
