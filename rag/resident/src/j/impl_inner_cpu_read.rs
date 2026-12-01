use crate::b::arena_buf::ArenaBuf;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::h::inner_cpu::InnerCpu;
use crate::a::raw_buf::RawBuf;
use crate::b::region_handle::RegionHandle;
use crate::a::lock::lock;
use std::ops::Index;
use std::result::Result::Ok;
use std::result::Result;

impl InnerCpu {
    pub(crate) fn read(
        &self,
        region: &RegionHandle,
        offset: u64,
        dst: &mut [u8],
    ) -> Result<(), BackendErrorMemory> {
        let (buf, start) = self.locate(region, offset, dst.len() as u64)?;
        if dst.is_empty() {
            return Ok(());
        }
        let data = lock(&buf.data);
        dst.copy_from_slice(&data.as_slice()[start..start + dst.len()]);
        Ok(())
    }
}
