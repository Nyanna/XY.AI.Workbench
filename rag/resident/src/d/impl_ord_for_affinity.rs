use crate::c::affinity::Affinity;
use crate::a::device_handle::DeviceHandle;
use crate::b::region_handle::RegionHandle;
use std::cmp::Ord;
use std::cmp::Ordering;

impl Ord for Affinity {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Affinity::Region(a), Affinity::Region(b)) => a.cmp(b),
            (Affinity::Region(_), Affinity::Device(_)) => Ordering::Less,
            (Affinity::Device(_), Affinity::Region(_)) => Ordering::Greater,
            (Affinity::Device(a), Affinity::Device(b)) => device_rank(a).cmp(&device_rank(b)),
        }
    }
}

fn device_rank(d: &DeviceHandle) -> (u8, u32) {
    match d {
        DeviceHandle::Gpu(n) => (1, *n),
        _ => (0, 0),
    }
}
