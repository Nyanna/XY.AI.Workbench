use crate::a::batch_error_batching::BatchErrorBatching;
use crate::a::encoding_error::EncodingError;
use crate::a::normalize_error::NormalizeError;
use crate::b::text_encoding_error::TextEncodingError;
use std::fmt;

impl fmt::Display for TextEncodingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TextEncodingError::NoInputTexts => write!(f, "keine Eingabetexte"),
            TextEncodingError::Normalize(e) => {
                write!(f, "Normalisierung fehlgeschlagen: {}", e.0)
            }
            TextEncodingError::Schema(e) => write!(f, "{e}"),
            TextEncodingError::Batch(e) => {
                write!(f, "Batch-Bildung fehlgeschlagen: {e:?}")
            }
        }
    }
}
