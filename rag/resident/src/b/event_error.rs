use crate::a::device_handle::DeviceHandle;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EventError {
    pub(crate) device: DeviceHandle,
    pub(crate) cause: String,
}

#[cfg(test)]
#[path = "test/event_error.rs"]
mod tests;
