use crate::i::cpu_region_access::CpuRegionAccess;
use crate::b::region_handle::RegionHandle;
use std::fmt;

impl fmt::Debug for CpuRegionAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CpuRegionAccess").field("region", &self.region).finish()
    }
}
