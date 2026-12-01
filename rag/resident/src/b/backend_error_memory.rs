use crate::a::access_error::AccessError;
use crate::a::adapter_error::AdapterError;
use crate::a::arena_kind::ArenaKind;
use crate::a::budget_error::BudgetError;
use crate::a::transfer_direction::TransferDirection;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BackendErrorMemory {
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

#[cfg(test)]
#[path = "test/backend_error_memory.rs"]
mod tests;
