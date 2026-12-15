use crate::a::level_level::LevelLevel;
use crate::b::ptr_cell::PtrCell;
use std::any::Any;
use std::marker::Send;
use std::marker::Sync;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

impl PtrCell {
    /// # Safety
    /// `ptr` must be 8-aligned, valid for reads and writes of 8 bytes, accessed only
    /// atomically, and must stay valid as long as `keepalive` lives.
    unsafe fn from_raw(
        level: LevelLevel,
        ptr: NonNull<AtomicU64>,
        keepalive: Arc<dyn Any + Send + Sync>,
    ) -> PtrCell {
        PtrCell {
            ptr,
            _keepalive: keepalive,
            level,
        }
    }
}
