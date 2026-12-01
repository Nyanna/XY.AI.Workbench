use crate::a::device_kind::DeviceKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::vec::Vec;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct IdleNotification {
    pub(crate) idle_devices: Vec<DeviceKind>,
}
