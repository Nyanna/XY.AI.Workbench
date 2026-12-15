use crate::a::access_error::AccessError;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::block::Block;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::region_handle::RegionHandle;
use crate::a::read_gpu::readGpu;
use crate::c::slot_of::slot_of;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::ops::Fn;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::RwLockReadGuard;
use crate::a::access_error::AccessError::OutOfBounds;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::b::backend_error_memory::BackendErrorMemory::Access;
use crate::b::backend_error_memory::BackendErrorMemory::ArenaMismatch;

impl GpuBackendGpu {
    /// Locks the mapped block and validates an access; returns the guard and the host address.
    pub(crate) fn mapped_span(
        &self,
        region: &RegionHandle,
        offset: usize,
        len: usize,
    ) -> Result<(RwLockReadGuard<'_, Option<Block>>, *mut u8), BackendErrorMemory> {
        if region.arena() != MappedHost {
            return Err(ArenaMismatch {
                expected: MappedHost,
                found: region.arena(),
            });
        }
        let guard = readGpu(&self.blocks[slot_of(MappedHost)]);
        let ptr = {
            let (_, block, _) = self.resolve(&guard, region)?;
            let region_len = usize::try_from(region.len()).unwrap_or(usize::MAX);
            let out_of_bounds = || {
                Access(OutOfBounds {
                    offset,
                    len,
                    region_len,
                })
            };
            let rel = u64::try_from(offset).map_err(|_| out_of_bounds())?;
            let count = u64::try_from(len).map_err(|_| out_of_bounds())?;
            let rel_end = rel.checked_add(count).ok_or_else(out_of_bounds)?;
            if rel_end > region.len() {
                return Err(out_of_bounds());
            }
            let start = region.offset().checked_add(rel).ok_or_else(out_of_bounds)?;
            let end = start.checked_add(count).ok_or_else(out_of_bounds)?;
            if end > block.len || block.host.is_null() {
                return Err(out_of_bounds());
            }
            let start = usize::try_from(start).map_err(|_| out_of_bounds())?;
            unsafe { block.host.add(start) }
        };
        Ok((guard, ptr))
    }
}
