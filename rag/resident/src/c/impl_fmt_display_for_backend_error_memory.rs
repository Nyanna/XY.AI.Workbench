use crate::a::access_error::AccessError;
use crate::a::adapter_error::AdapterError;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget_error::BudgetError;
use crate::a::transfer_direction::TransferDirection;
use std::fmt;
use crate::b::backend_error_memory::BackendErrorMemory::Access;
use crate::b::backend_error_memory::BackendErrorMemory::Adapter;
use crate::b::backend_error_memory::BackendErrorMemory::AllocationFailed;
use crate::b::backend_error_memory::BackendErrorMemory::ArenaMismatch;
use crate::b::backend_error_memory::BackendErrorMemory::Budget;
use crate::b::backend_error_memory::BackendErrorMemory::DeviceMemoryUnavailable;
use crate::b::backend_error_memory::BackendErrorMemory::OutOfMemory;
use crate::b::backend_error_memory::BackendErrorMemory::StaleRegion;
use crate::b::backend_error_memory::BackendErrorMemory::Transfer;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for BackendErrorMemory {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            OutOfMemory { arena, requested, free } => {
                write!(
                    f,
                    "out of memory in arena {arena:?}: requested {requested}, free {free}"
                )
            }
            AllocationFailed => f.write_str("Allokation fehlgeschlagen"),
            StaleRegion => f.write_str("stale Region"),
            DeviceMemoryUnavailable(reason) => {
                write!(f, "Device-Speicher nicht verfügbar: {reason}")
            }
            Transfer { direction, reason } => {
                write!(f, "transfer {direction:?} failed: {reason}")
            }
            ArenaMismatch { expected, found } => {
                write!(f, "arena mismatch: expected {expected:?}, found {found:?}")
            }
            Budget(e) => write!(f, "budget: {e}"),
            Access(e) => write!(f, "access: {e}"),
            Adapter(e) => write!(f, "adapter: {e}"),
        }
    }
}
