use crate::a::batch_error_batching::BatchErrorBatching;
use crate::a::normalize_error::NormalizeError;
use crate::b::text_encoding_error::TextEncodingError;
use crate::a::encoding_error::EncodingError as SchemaError;
use std::string::ToString;

#[test]
fn error_display_textsText() {
    assert_eq!(TextEncodingError::NoInputTexts.to_string(), "keine Eingabetexte");
    assert_eq!(
        TextEncodingError::Normalize(NormalizeError("x".to_string())).to_string(),
        "Normalisierung fehlgeschlagen: x"
    );
    assert_eq!(
        TextEncodingError::Schema(SchemaError::Tokenize { cause : "y".to_string() })
        .to_string(), "Tokenisierung fehlgeschlagen: y"
    );
    assert_eq!(
        TextEncodingError::Schema(SchemaError::InvalidSchema { reason : "z".to_string()
        }).to_string(), "ungültiges Encoding-Schema: z"
    );
    assert_eq!(
        TextEncodingError::Batch(BatchErrorBatching::InvalidConfig).to_string(),
        "Batch-Bildung fehlgeschlagen: InvalidConfig"
    );
}
