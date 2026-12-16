use crate::a::detect_error::DetectError;
use std::fmt;

impl fmt::Display for DetectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DetectError::NoGpuSupport => write!(f, "gpu device requested but no gpu probe was given"),
            DetectError::NoDeviceContext => write!(f, "gpu probe has no device context"),
            DetectError::UnsupportedDevice(kind) => write!(f, "unsupported device kind: {kind}"),
        }
    }
}
