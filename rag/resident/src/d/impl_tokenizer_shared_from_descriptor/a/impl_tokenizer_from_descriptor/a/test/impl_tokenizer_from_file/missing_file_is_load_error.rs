use crate::a::tokenizer::TokenizerTokenizer;
use crate::a::tokenizer_error::TokenizerError;
use std::path::Path;
use std::string::ToString;

#[test]
fn missing_file_is_load_error() {
    let err = TokenizerTokenizer::from_file(Path::new("/nonexistent/tokenizer.json"), 8)
        .err()
        .unwrap();
    assert!(matches!(err, TokenizerError::Load { .. }));
    assert!(err.to_string().starts_with("Tokenizer-Datei nicht ladbar"));
}
