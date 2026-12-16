use crate::b::text_encoding_error::TextEncodingError::Batch;
use crate::b::text_encoding_error::TextEncodingError::NoInputTexts;
use crate::b::text_encoding_error::TextEncodingError::Normalize;
use crate::b::text_encoding_error::TextEncodingError::Schema;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::a::encoding_error::EncodingError;
use crate::a::normalize_error::NormalizeError;
use crate::b::text_encoding_error::TextEncodingError;
use std::fmt;

impl Display for TextEncodingError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NoInputTexts => write!(f, "keine Eingabetexte"),
            Normalize(e) => {
                write!(f, "Normalisierung fehlgeschlagen: {}", e.0)
            }
            Schema(e) => write!(f, "{e}"),
            Batch(e) => {
                write!(f, "Batch-Bildung fehlgeschlagen: {e:?}")
            }
        }
    }
}
