use crate::a::encoder_build_error::EncoderBuildError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_stringsEncoderBuild() {
    let e = EncoderBuildError::Incompatible {
        reason: "x".into(),
    };
    assert_eq!(e.to_string(), "inkompatibel: x");
    let e = EncoderBuildError::Load {
        reason: "y".into(),
    };
    assert_eq!(e.to_string(), "Load-Error: y");
    let e = EncoderBuildError::WeightNameMismatch {
        name: "z".into(),
    };
    assert_eq!(e.to_string(), "Gewichtsname passt nicht: z");
    let _: &dyn std::error::Error = &e;
}
