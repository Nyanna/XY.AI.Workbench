use crate::a::host_region::HostRegion;
use std::fmt;

impl fmt::Debug for HostRegion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HostRegion").field("len", &self.len).finish()
    }
}
