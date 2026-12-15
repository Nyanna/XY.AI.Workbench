use crate::a::access_error::AccessError;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_region_access::CpuRegionAccess;
use crate::h::inner_cpu::InnerCpu;
use crate::b::region_backend::RegionBackend;
use crate::b::region_handle::RegionHandle;
use std::result::Result;
use std::string::ToString;
use crate::a::access_error::AccessError::Backend;

impl RegionBackend for CpuRegionAccess {
    fn len(&self) -> usize {
        self.len
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        self.inner
            .read(&self.region, offset as u64, dst)
            .map_err(|e| Backend(e.to_string()))
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        self.inner
            .write(&self.region, offset as u64, src)
            .map_err(|e| Backend(e.to_string()))
    }
}
