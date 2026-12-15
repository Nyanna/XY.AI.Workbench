use crate::a::encoder_build_error::EncoderBuildError;
use std::convert::Into;
use std::string::ToString;
use crate::a::encoder_build_error::EncoderBuildError::Incompatible;
use crate::a::encoder_build_error::EncoderBuildError::Load;
use crate::a::encoder_build_error::EncoderBuildError::WeightNameMismatch;
use std::error::Error;

#[test]
fn error_display_stringsEncoderBuild() {
    let e = Incompatible {
        reason: "x".into(),
    };
    assert_eq!(e.to_string(), "inkompatibel: x");
    let e = Load {
        reason: "y".into(),
    };
    assert_eq!(e.to_string(), "Load-Error: y");
    let e = WeightNameMismatch {
        name: "z".into(),
    };
    assert_eq!(e.to_string(), "Gewichtsname passt nicht: z");
    let _: &dyn Error = &e;
}
