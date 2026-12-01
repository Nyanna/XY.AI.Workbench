use crate::a::transformer_error::TransformerError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_stringsTransformer() {
    assert_eq!(
        TransformerError::Incompatible { reason : "x".into() } .to_string(),
        "inkompatible Modellkonfiguration: x"
    );
    assert_eq!(
        TransformerError::WeightNameMismatch { name : "n".into() } .to_string(),
        "Gewichtsname passt nicht: n"
    );
    assert_eq!(
        TransformerError::Load { reason : "r".into() } .to_string(), "Load-Error: r"
    );
    assert_eq!(
        TransformerError::EncodingFailed { reason : "e".into() } .to_string(),
        "Encoding fehlgeschlagen: e"
    );
}
