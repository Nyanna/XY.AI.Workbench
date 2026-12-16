use crate::a::encoder_build_error::EncoderBuildError::Incompatible;
use crate::a::encoder_build_error::EncoderBuildError::Load;
use crate::a::encoder_build_error::EncoderBuildError::WeightNameMismatch;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::encoder_build_error::EncoderBuildError;
use std::fmt;

impl Display for EncoderBuildError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Incompatible { reason } => {
                write!(f, "inkompatibel: {reason}")
            }
            Load { reason } => write!(f, "Load-Error: {reason}"),
            WeightNameMismatch { name } => {
                write!(f, "Gewichtsname passt nicht: {name}")
            }
        }
    }
}
