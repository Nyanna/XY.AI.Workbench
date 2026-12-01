use crate::a::encoding_error::EncodingError;
use std::string::ToString;

#[test]
fn error_display_textsEncoding() {
    assert_eq!(
        EncodingError::InvalidSchema { reason : "r".to_string() } .to_string(),
        "ungültiges Encoding-Schema: r"
    );
    assert_eq!(
        EncodingError::Tokenize { cause : "c".to_string() } .to_string(),
        "Tokenisierung fehlgeschlagen: c"
    );
}
