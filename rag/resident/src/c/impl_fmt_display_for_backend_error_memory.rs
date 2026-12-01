use crate::a::access_error::AccessError;
use crate::a::adapter_error::AdapterError;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget_error::BudgetError;
use crate::a::transfer_direction::TransferDirection;
use std::fmt;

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
