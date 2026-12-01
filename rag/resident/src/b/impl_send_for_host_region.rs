use crate::a::host_region::HostRegion;
use std::marker::Send;

unsafe impl Send for HostRegion {}
