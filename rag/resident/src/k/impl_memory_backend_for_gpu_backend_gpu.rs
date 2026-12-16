use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::block::Block;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::a::driver_query_gpu::DriverQueryGpu;
use crate::d::event::Event;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::b::mib::mib;
use crate::a::read_gpu::readGpu;
use crate::c::rounded_len::rounded_len::rounded_len;
use crate::c::slot_of::slot_of;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::b::backend_error_memory::BackendErrorMemory::AllocationFailed;
use log::debug;
use std::cmp::PartialEq;
use std::result::Result::Ok;
use std::result::Result;

impl MemoryBackend for GpuBackendGpu {
    fn allocate(
        &self,
        arena: ArenaKind,
        size: u64,
        align: u64,
    ) -> Result<RegionHandle, BackendErrorMemory> {
        let len = rounded_len(size, align)?;
        let allocator = self
            .allocators
            .allocator(arena)
            .ok_or(AllocationFailed)?;
        let region = allocator.allocate(len)?;
        debug_assert_eq!(region.offset() % align, 0);
        Ok(region)
    }

    fn available(&self, arena: ArenaKind) -> Result<u64, BackendErrorMemory> {
        if arena == Staging || readGpu(&self.blocks[slot_of(arena)]).is_none() {
            return Ok(0);
        }
        Ok(self.allocators.allocator(arena).map_or(0, |a| a.available()))
    }

    fn budget(&self) -> Result<Budget, BackendErrorMemory> {
        let budget = Budget::from_query(&self.query, 0)?;
        debug!(
            "gpu backend {}: budget free {} MiB, total {} MiB", self.ordinal, mib(budget
            .free), mib(budget.total)
        );
        Ok(budget)
    }

    fn free(&self, region: &RegionHandle) -> Result<(), BackendErrorMemory> {
        self.allocators.allocator_for(region)?.free(region)?;
        Ok(())
    }

    fn free_deferred(
        &self,
        region: &RegionHandle,
        event: Event,
    ) -> Result<(), BackendErrorMemory> {
        self.allocators.allocator_for(region)?.free_deferred(region, event)?;
        Ok(())
    }
}
