use crate::a::arena_kind::ArenaKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AllocatorError {
    /// Exhaustion. `free` is the immediately available amount (see `Allocator::available`).
    OutOfMemory { arena: ArenaKind, requested: u64, free: u64 },
    /// Any other allocation failure.
    AllocationFailed,
    /// Region invalid, foreign, not live or already pending.
    StaleRegion,
}

#[cfg(test)]
#[path = "test/allocator_error.rs"]
mod tests;
