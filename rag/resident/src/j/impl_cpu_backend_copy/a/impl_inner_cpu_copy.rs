use crate::b::arena_buf::ArenaBuf;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::h::inner_cpu::InnerCpu;
use crate::a::raw_buf::RawBuf;
use crate::b::region_handle::RegionHandle;
use crate::a::lock::lock;
use crate::b::backend_error_memory::BackendErrorMemory::AllocationFailed;
use crate::b::backend_error_memory::BackendErrorMemory::StaleRegion;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl InnerCpu {
    pub(crate) fn copy(&self, src: &RegionHandle, dst: &RegionHandle) -> Result<(), BackendErrorMemory> {
        let (src_buf, src_start) = self.locate(src, 0, src.len())?;
        let (dst_buf, dst_start) = self.locate(dst, 0, src.len())?;
        let n = usize::try_from(src.len()).map_err(|_| StaleRegion)?;
        if n == 0 {
            return Ok(());
        }
        if src.arena() == dst.arena() {
            let mut data = lock(&dst_buf.data);
            data.as_mut_slice().copy_within(src_start..src_start + n, dst_start);
            return Ok(());
        }
        let mut staging: Vec<u8> = Vec::new();
        staging.try_reserve_exact(n).map_err(|_| AllocationFailed)?;
        {
            let data = lock(&src_buf.data);
            staging.extend_from_slice(&data.as_slice()[src_start..src_start + n]);
        }
        let mut data = lock(&dst_buf.data);
        data.as_mut_slice()[dst_start..dst_start + n].copy_from_slice(&staging);
        Ok(())
    }
}
