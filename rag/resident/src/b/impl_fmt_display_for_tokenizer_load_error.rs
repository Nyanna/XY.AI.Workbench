use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use std::fmt;

impl Display for TokenizerLoadError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Load { path, cause } => {
                write!(
                    f, "Tokenizer konnte nicht geladen werden ({}): {}", path.display(),
                    cause
                )
            }
            Self::NoPadToken { id } => {
                write!(f, "kein Pad-Token gefunden (Tokenizer {id})")
            }
            Self::Truncation { id, cause } => {
                write!(f, "Trunkierung abgelehnt (Tokenizer {id}): {cause}")
            }
            Self::Normalization { id, cause } => {
                write!(f, "Normalisierung abgelehnt (Tokenizer {id}): {cause}")
            }
        }
    }
}
