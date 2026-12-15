use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget::Budget;
use crate::i::cpu_backend::CpuBackend;
use crate::d::event::Event;
use crate::h::inner_cpu::InnerCpu;
use crate::a::mem_info::MemInfo;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::c::rounded_len::rounded_len::rounded_len;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::backend_error_memory::BackendErrorMemory::AllocationFailed;

impl MemoryBackend for CpuBackend {
    fn allocate(
        &self,
        arena: ArenaKind,
        size: u64,
        align: u64,
    ) -> Result<RegionHandle, BackendErrorMemory> {
        let len = rounded_len(size, align)?;
        let allocator = self
            .inner
            .allocators
            .allocator(arena)
            .ok_or(AllocationFailed)?;
        let region = allocator.allocate(len)?;
        debug_assert_eq!(region.offset() % align, 0);
        Ok(region)
    }

    fn available(&self, arena: ArenaKind) -> Result<u64, BackendErrorMemory> {
        Ok(self.inner.allocators.allocator(arena).map_or(0, |a| a.available()))
    }

    fn budget(&self) -> Result<Budget, BackendErrorMemory> {
        let info = self.inner.sums();
        Ok(Budget {
            free: info.free,
            total: info.total,
            generation_reserve: self.inner.generation_reserve,
        })
    }

    fn free(&self, region: &RegionHandle) -> Result<(), BackendErrorMemory> {
        let region = self.inner.resolve(region)?;
        self.inner.allocators.allocator_for(&region)?.free(&region)?;
        Ok(())
    }

    fn free_deferred(
        &self,
        region: &RegionHandle,
        event: Event,
    ) -> Result<(), BackendErrorMemory> {
        let region = self.inner.resolve(region)?;
        self.inner.allocators.allocator_for(&region)?.free_deferred(&region, event)?;
        Ok(())
    }
}
