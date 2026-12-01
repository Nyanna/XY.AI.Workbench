use crate::a::tokenizer_load_error::TokenizerLoadError;
use std::convert::From;
use std::convert::Into;
use std::path::PathBuf;
use std::string::ToString;

#[test]
fn error_display_textsTokenizer() {
    let p = PathBuf::from("/x/tokenizer.json");
    assert_eq!(
        TokenizerLoadError::Load { path : p, cause : "boom".into() } .to_string(),
        "Tokenizer konnte nicht geladen werden (/x/tokenizer.json): boom"
    );
    assert_eq!(
        TokenizerLoadError::NoPadToken { id : "t".into() } .to_string(),
        "kein Pad-Token gefunden (Tokenizer t)"
    );
    assert_eq!(
        TokenizerLoadError::Truncation { id : "t".into(), cause : "c".into() }
        .to_string(), "Trunkierung abgelehnt (Tokenizer t): c"
    );
    assert_eq!(
        TokenizerLoadError::Normalization { id : "t".into(), cause : "c".into() }
        .to_string(), "Normalisierung abgelehnt (Tokenizer t): c"
    );
}
