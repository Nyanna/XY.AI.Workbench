use crate::a::encoder_error::EncoderError::Incompatible;
use crate::a::encoder_error::EncoderError;
use std::convert::Into;
use std::string::String;

pub(crate) fn incompatibleEncoderInterface(
    what: &'static str,
    expected: impl Into<String>,
    actual: impl Into<String>,
) -> EncoderError {
    Incompatible {
        what,
        expected: expected.into(),
        actual: actual.into(),
    }
}
