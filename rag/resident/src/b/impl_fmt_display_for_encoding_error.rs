use crate::a::encoding_error::EncodingError;
use std::fmt;

impl fmt::Display for EncodingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EncodingError::InvalidSchema { reason } => {
                write!(f, "ungültiges Encoding-Schema: {reason}")
            }
            EncodingError::Tokenize { cause } => {
                write!(f, "Tokenisierung fehlgeschlagen: {cause}")
            }
        }
    }
}
