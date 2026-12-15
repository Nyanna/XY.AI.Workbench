use crate::a::transformer_error::TransformerError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for TransformerError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Incompatible { reason } => {
                write!(f, "inkompatible Modellkonfiguration: {reason}")
            }
            WeightNameMismatch { name } => {
                write!(f, "Gewichtsname passt nicht: {name}")
            }
            Load { reason } => write!(f, "Load-Error: {reason}"),
            EncodingFailed { reason } => {
                write!(f, "Encoding fehlgeschlagen: {reason}")
            }
        }
    }
}
