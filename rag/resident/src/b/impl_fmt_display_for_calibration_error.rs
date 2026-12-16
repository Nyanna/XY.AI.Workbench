use crate::a::calibration_error::CalibrationError::Backend;
use crate::a::calibration_error::CalibrationError::Capability;
use crate::a::calibration_error::CalibrationError::InvalidName;
use crate::a::calibration_error::CalibrationError::Model;
use crate::a::calibration_error::CalibrationError::TargetMismatch;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::calibration_error::CalibrationError;
use std::fmt;

impl Display for CalibrationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Capability => write!(f, "empty capability set"),
            InvalidName(n) => {
                write!(f, "invalid axis or value name: {n}")
            }
            Model(r) => write!(f, "invalid model descriptor: {r}"),
            TargetMismatch => {
                write!(f, "target model id does not match model")
            }
            Backend(m) => write!(f, "backend failure: {m}"),
        }
    }
}
