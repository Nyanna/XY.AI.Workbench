use crate::a::access_error::AccessError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::mem_backend_cpu::MemBackendCpu;
use crate::b::region_backend::RegionBackend;
use crate::a::lock::lock;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;

impl RegionBackend for MemBackendCpu {
    fn len(&self) -> usize {
        lock(&self.0).len()
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        dst.copy_from_slice(&lock(&self.0)[offset..offset + dst.len()]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        lock(&self.0)[offset..offset + src.len()].copy_from_slice(src);
        Ok(())
    }
}
