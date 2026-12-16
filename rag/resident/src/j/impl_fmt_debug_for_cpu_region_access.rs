use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::i::cpu_region_access::CpuRegionAccess;
use crate::b::region_handle::RegionHandle;
use std::fmt;

impl Debug for CpuRegionAccess {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("CpuRegionAccess").field("region", &self.region).finish()
    }
}
