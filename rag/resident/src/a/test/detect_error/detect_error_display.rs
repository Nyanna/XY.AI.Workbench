use crate::a::detect_error::DetectError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn detect_error_display() {
    assert!(DetectError::NoGpuSupport.to_string().contains("gpu"));
    assert!(DetectError::NoDeviceContext.to_string().contains("context"));
    assert!(DetectError::UnsupportedDevice("x".into()).to_string().contains('x'));
}
