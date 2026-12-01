use crate::a::device_handle::DeviceHandle;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Affinity {
    Region(RegionHandle),
    Device(DeviceHandle),
}
