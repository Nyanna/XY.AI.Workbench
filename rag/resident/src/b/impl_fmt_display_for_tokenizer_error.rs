use crate::a::tokenizer_error::TokenizerError;
use std::fmt;

impl fmt::Display for TokenizerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenizerError::Load { path, reason } => {
                write!(
                    f, "Tokenizer-Datei nicht ladbar ({}): {}", path.display(), reason
                )
            }
            TokenizerError::Encode { reason } => {
                write!(f, "Tokenisierung fehlgeschlagen: {}", reason)
            }
            TokenizerError::InvalidConfig { reason } => {
                write!(f, "ungültige Tokenizer-Konfiguration: {}", reason)
            }
        }
    }
}
