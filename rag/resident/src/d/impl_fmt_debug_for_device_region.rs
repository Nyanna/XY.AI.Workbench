use crate::c::device_region::DeviceRegion;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for DeviceRegion {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("DeviceRegion")
            .field("dev", &self.dev)
            .field("len", &self.len)
            .finish()
    }
}
