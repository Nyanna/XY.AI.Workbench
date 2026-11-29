//! Memory-backend contract shared by the CPU and GPU backends.
use std::fmt;
use super::super::_4::a::allocator::AllocatorError;
use super::super::_4::a::library_adapter::AdapterError;
use super::super::_4::_3::a::region_handle::RegionHandle;
use super::super::_4::_3::_2::a::arenas::{ArenaKind, Budget, BudgetError};
use super::super::_4::_3::_2::a::memory_access::AccessError;
use super::super::_4::_3::_2::_1::device_lane_event::Event;
/// Every allocation length is rounded up to a multiple of this value, so every region offset is one too.
pub const ALLOC_GRANULE: u64 = 256;
/// Largest supported alignment (power of two).
pub const MAX_ALIGNMemory: u64 = 256;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferDirection {
    D2D,
    H2D,
    D2H,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackendErrorMemory {
    /// Exhaustion. `requested` is the rounded length, `free` is `Allocator::available`.
    OutOfMemory { arena: ArenaKind, requested: u64, free: u64 },
    /// Invalid request or a failure that is not exhaustion.
    AllocationFailed,
    StaleRegion,
    DeviceMemoryUnavailable(String),
    Transfer { direction: TransferDirection, reason: String },
    ArenaMismatch { expected: ArenaKind, found: ArenaKind },
    Budget(BudgetError),
    Access(AccessError),
    Adapter(AdapterError),
}
impl fmt::Display for BackendErrorMemory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackendErrorMemory::OutOfMemory { arena, requested, free } => {
                write!(
                    f,
                    "out of memory in arena {arena:?}: requested {requested}, free {free}"
                )
            }
            BackendErrorMemory::AllocationFailed => f.write_str("Allokation fehlgeschlagen"),
            BackendErrorMemory::StaleRegion => f.write_str("stale Region"),
            BackendErrorMemory::DeviceMemoryUnavailable(reason) => {
                write!(f, "Device-Speicher nicht verfügbar: {reason}")
            }
            BackendErrorMemory::Transfer { direction, reason } => {
                write!(f, "transfer {direction:?} failed: {reason}")
            }
            BackendErrorMemory::ArenaMismatch { expected, found } => {
                write!(f, "arena mismatch: expected {expected:?}, found {found:?}")
            }
            BackendErrorMemory::Budget(e) => write!(f, "budget: {e}"),
            BackendErrorMemory::Access(e) => write!(f, "access: {e}"),
            BackendErrorMemory::Adapter(e) => write!(f, "adapter: {e}"),
        }
    }
}
impl std::error::Error for BackendErrorMemory {}
impl From<AllocatorError> for BackendErrorMemory {
    fn from(e: AllocatorError) -> Self {
        match e {
            AllocatorError::OutOfMemory { arena, requested, free } => {
                BackendErrorMemory::OutOfMemory {
                    arena,
                    requested,
                    free,
                }
            }
            AllocatorError::AllocationFailed => BackendErrorMemory::AllocationFailed,
            AllocatorError::StaleRegion => BackendErrorMemory::StaleRegion,
        }
    }
}
impl From<BudgetError> for BackendErrorMemory {
    fn from(e: BudgetError) -> Self {
        BackendErrorMemory::Budget(e)
    }
}
impl From<AccessError> for BackendErrorMemory {
    fn from(e: AccessError) -> Self {
        BackendErrorMemory::Access(e)
    }
}
impl From<AdapterError> for BackendErrorMemory {
    fn from(e: AdapterError) -> Self {
        BackendErrorMemory::Adapter(e)
    }
}
/// Validates an allocation request and returns the length rounded up to `ALLOC_GRANULE`.
///
/// `size` must be non-zero, `align` a power of two in `1..=MAX_ALIGN`, and the rounding must not overflow.
pub fn rounded_len(size: u64, align: u64) -> Result<u64, BackendErrorMemory> {
    if size == 0 || !align.is_power_of_two() || align > MAX_ALIGNMemory {
        return Err(BackendErrorMemory::AllocationFailed);
    }
    let padded = size
        .checked_add(ALLOC_GRANULE - 1)
        .ok_or(BackendErrorMemory::AllocationFailed)?;
    Ok(padded / ALLOC_GRANULE * ALLOC_GRANULE)
}
/// Allocation interface common to all backends.
///
/// Regions are addressed by `RegionHandle`; no address of backing memory crosses this interface.
/// Data movement is backend specific (synchronous byte access on the CPU, asynchronous transfers
/// with events on the GPU) and therefore not part of this trait.
pub trait MemoryBackend: Send + Sync {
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
