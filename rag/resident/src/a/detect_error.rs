use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DetectError {
    NoGpuSupport,
    NoDeviceContext,
    UnsupportedDevice(String),
}

#[cfg(test)]
#[path = "test/detect_error.rs"]
mod tests;
