use crate::a::host_region::HostRegion;
use std::marker::Sync;

unsafe impl Sync for HostRegion {}
