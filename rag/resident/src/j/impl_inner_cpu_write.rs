use crate::b::arena_buf::ArenaBuf;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::h::inner_cpu::InnerCpu;
use crate::a::raw_buf::RawBuf;
use crate::b::region_handle::RegionHandle;
use crate::a::lock::lock;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;

impl InnerCpu {
    pub(crate) fn write(
        &self,
        region: &RegionHandle,
        offset: u64,
        src: &[u8],
    ) -> Result<(), BackendErrorMemory> {
        let (buf, start) = self.locate(region, offset, src.len() as u64)?;
        if src.is_empty() {
            return Ok(());
        }
        let mut data = lock(&buf.data);
        data.as_mut_slice()[start..start + src.len()].copy_from_slice(src);
        Ok(())
    }
}
