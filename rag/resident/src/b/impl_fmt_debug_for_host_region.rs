use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::host_region::HostRegion;
use std::fmt;

impl Debug for HostRegion {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("HostRegion").field("len", &self.len).finish()
    }
}
