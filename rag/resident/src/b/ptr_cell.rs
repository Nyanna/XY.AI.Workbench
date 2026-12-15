use crate::a::level_level::LevelLevel;
use std::any::Any;
use std::marker::Send;
use std::marker::Sync;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

/// A naturally aligned 8-byte pointer slot in shared memory.
pub(crate) struct PtrCell {
    pub(crate) ptr: NonNull<AtomicU64>,
    pub(crate) _keepalive: Arc<dyn Any + Send + Sync>,
    pub(crate) level: LevelLevel,
}

#[cfg(test)]
#[path = "test/ptr_cell.rs"]
mod tests;
