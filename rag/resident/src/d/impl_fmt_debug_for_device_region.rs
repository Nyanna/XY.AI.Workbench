use crate::c::device_region::DeviceRegion;
use std::fmt;

impl fmt::Debug for DeviceRegion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeviceRegion")
            .field("dev", &self.dev)
            .field("len", &self.len)
            .finish()
    }
}
