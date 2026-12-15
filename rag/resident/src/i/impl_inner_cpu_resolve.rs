use crate::b::backend_error_memory::BackendErrorMemory;
use crate::e::bookkeeping::Bookkeeping;
use crate::h::inner_cpu::InnerCpu;
use crate::b::region_handle::RegionHandle;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::backend_error_memory::BackendErrorMemory::StaleRegion;

impl InnerCpu {
    /// Returns the handle if it denotes a live region.
    pub(crate) fn resolve(&self, handle: &RegionHandle) -> Result<RegionHandle, BackendErrorMemory> {
        if !self.bookkeeping.is_live(handle) {
            return Err(StaleRegion);
        }
        Ok(*handle)
    }
}
