use crate::a::doorbell_cell::DoorbellCell;
use std::any::Any;
use std::marker::Send;
use std::marker::Sync;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

impl DoorbellCell {
    /// # Safety
    /// `ptr` must be 8-aligned, valid for reads and writes of 8 bytes and accessed
    /// only atomically, and must stay valid as long as `keepalive` lives.
    /// The cell content is the caller's responsibility (initially 0).
    pub(crate) unsafe fn from_raw(
        ptr: NonNull<AtomicU64>,
        keepalive: Arc<dyn Any + Send + Sync>,
    ) -> DoorbellCell {
        DoorbellCell {
            ptr,
            _keepalive: keepalive,
        }
    }
}
