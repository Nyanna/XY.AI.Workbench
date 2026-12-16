use crate::a::calibration_error::CalibrationError;
use std::fmt;

impl fmt::Display for CalibrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalibrationError::Capability => write!(f, "empty capability set"),
            CalibrationError::InvalidName(n) => {
                write!(f, "invalid axis or value name: {n}")
            }
            CalibrationError::Model(r) => write!(f, "invalid model descriptor: {r}"),
            CalibrationError::TargetMismatch => {
                write!(f, "target model id does not match model")
            }
            CalibrationError::Backend(m) => write!(f, "backend failure: {m}"),
        }
    }
}
