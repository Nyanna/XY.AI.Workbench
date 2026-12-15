use crate::a::detect_error::DetectError;
use std::fmt;
use crate::a::detect_error::DetectError::NoDeviceContext;
use crate::a::detect_error::DetectError::NoGpuSupport;
use crate::a::detect_error::DetectError::UnsupportedDevice;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for DetectError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NoGpuSupport => write!(f, "gpu device requested but no gpu probe was given"),
            NoDeviceContext => write!(f, "gpu probe has no device context"),
            UnsupportedDevice(kind) => write!(f, "unsupported device kind: {kind}"),
        }
    }
}
