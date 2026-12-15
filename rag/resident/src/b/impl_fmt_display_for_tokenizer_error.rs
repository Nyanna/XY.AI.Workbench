use crate::a::tokenizer_error::TokenizerError;
use std::fmt;
use crate::a::tokenizer_error::TokenizerError::Encode;
use crate::a::tokenizer_error::TokenizerError::InvalidConfig;
use crate::a::tokenizer_error::TokenizerError::Load;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for TokenizerError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Load { path, reason } => {
                write!(
                    f, "Tokenizer-Datei nicht ladbar ({}): {}", path.display(), reason
                )
            }
            Encode { reason } => {
                write!(f, "Tokenisierung fehlgeschlagen: {}", reason)
            }
            InvalidConfig { reason } => {
                write!(f, "ungültige Tokenizer-Konfiguration: {}", reason)
            }
        }
    }
}
