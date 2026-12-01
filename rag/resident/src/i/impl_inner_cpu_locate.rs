use crate::b::arena_buf::ArenaBuf;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::e::bookkeeping::Bookkeeping;
use crate::h::inner_cpu::InnerCpu;
use crate::b::region_handle::RegionHandle;
use std::convert::TryFrom;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl InnerCpu {
    /// Validates a `[offset, offset + len)` access of `region` and returns its buffer and absolute start.
    pub(crate) fn locate(
        &self,
        region: &RegionHandle,
        offset: u64,
        len: u64,
    ) -> Result<(&ArenaBuf, usize), BackendErrorMemory> {
        if !self.bookkeeping.is_live(region) {
            return Err(BackendErrorMemory::StaleRegion);
        }
        let end = offset.checked_add(len).ok_or(BackendErrorMemory::StaleRegion)?;
        if end > region.len() {
            return Err(BackendErrorMemory::StaleRegion);
        }
        let buf = self.buffers.get(&region.arena()).ok_or(BackendErrorMemory::StaleRegion)?;
        let start = region
            .offset()
            .checked_add(offset)
            .ok_or(BackendErrorMemory::StaleRegion)?;
        let abs_end = start.checked_add(len).ok_or(BackendErrorMemory::StaleRegion)?;
        if abs_end > buf.capacity {
            return Err(BackendErrorMemory::StaleRegion);
        }
        let start = usize::try_from(start).map_err(|_| BackendErrorMemory::StaleRegion)?;
        Ok((buf, start))
    }
}
