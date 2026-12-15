use crate::a::encoding_error::EncodingError;
use std::fmt;
use crate::a::encoding_error::EncodingError::InvalidSchema;
use crate::a::encoding_error::EncodingError::Tokenize;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for EncodingError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            InvalidSchema { reason } => {
                write!(f, "ungültiges Encoding-Schema: {reason}")
            }
            Tokenize { cause } => {
                write!(f, "Tokenisierung fehlgeschlagen: {cause}")
            }
        }
    }
}
