use crate::a::transformer_error::TransformerError;
use std::fmt;

impl fmt::Display for TransformerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransformerError::Incompatible { reason } => {
                write!(f, "inkompatible Modellkonfiguration: {reason}")
            }
            TransformerError::WeightNameMismatch { name } => {
                write!(f, "Gewichtsname passt nicht: {name}")
            }
            TransformerError::Load { reason } => write!(f, "Load-Error: {reason}"),
            TransformerError::EncodingFailed { reason } => {
                write!(f, "Encoding fehlgeschlagen: {reason}")
            }
        }
    }
}
