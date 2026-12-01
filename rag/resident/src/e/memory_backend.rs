use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget::Budget;
use crate::d::event::Event;
use crate::b::region_handle::RegionHandle;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

/// Allocation interface common to all backends.
///
/// Regions are addressed by `RegionHandle`; no address of backing memory crosses this interface.
/// Data movement is backend specific (synchronous byte access on the CPU, asynchronous transfers
/// with events on the GPU) and therefore not part of this trait.
pub(crate) trait MemoryBackend: Send + Sync {
    /// Allocates `rounded_len(size, align)` bytes in `arena`; the offset is a multiple of `ALLOC_GRANULE`.
    fn allocate(
        &self,
        arena: ArenaKind,
        size: u64,
        align: u64,
    ) -> Result<RegionHandle, BackendErrorMemory>;
    /// `StaleRegion` for foreign, not live, already pending or already freed regions.
    fn free(&self, region: &RegionHandle) -> Result<(), BackendErrorMemory>;
    /// The region stays live and counts as used until `event` completes.
    fn free_deferred(
        &self,
        region: &RegionHandle,
        event: Event,
    ) -> Result<(), BackendErrorMemory>;
    /// Memory budget as the backend measures it: arena sums on the CPU, the driver's view on the GPU.
    /// Only compare values taken from the same backend.
    fn budget(&self) -> Result<Budget, BackendErrorMemory>;
    /// Free bytes of one arena; 0 for an arena without capacity.
    fn available(&self, arena: ArenaKind) -> Result<u64, BackendErrorMemory>;
}

#[cfg(test)]
#[path = "test/memory_backend.rs"]
mod tests;
