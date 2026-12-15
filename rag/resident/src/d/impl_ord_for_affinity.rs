use crate::c::affinity::Affinity;
use crate::a::device_handle::DeviceHandle;
use crate::b::region_handle::RegionHandle;
use std::cmp::Ord;
use std::cmp::Ordering;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::c::affinity::Affinity::Device;
use crate::c::affinity::Affinity::Region;
use std::cmp::Ordering::Greater;
use std::cmp::Ordering::Less;

impl Ord for Affinity {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Region(a), Region(b)) => a.cmp(b),
            (Region(_), Device(_)) => Less,
            (Device(_), Region(_)) => Greater,
            (Device(a), Device(b)) => device_rank(a).cmp(&device_rank(b)),
        }
    }
}

fn device_rank(d: &DeviceHandle) -> (u8, u32) {
    match d {
        GpuHandle(n) => (1, *n),
        _ => (0, 0),
    }
}
