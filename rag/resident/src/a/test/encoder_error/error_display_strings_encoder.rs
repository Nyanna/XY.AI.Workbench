use crate::a::encoder_error::EncoderError::Incompatible;
use crate::a::encoder_error::EncoderError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_stringsEncoder() {
    let e = Incompatible {
        what: "input",
        expected: "[2, 4, 32]".into(),
        actual: "[2, 4, 8]".into(),
    };
    assert_eq!(
        e.to_string(), "inkompatibel: input: erwartet [2, 4, 32], tatsächlich [2, 4, 8]"
    );
    assert_eq!(EncoderError::Device("x".into()).to_string(), "Device-Error: x");
    assert_eq!(EncoderError::Memory("x".into()).to_string(), "Memory-Error: x");
    assert_eq!(
        EncoderError::Processing("x".into()).to_string(), "Verarbeitungsfehler: x"
    );
}
