use std::any::Any;
use std::marker::Send;
use std::marker::Sync;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

/// One 8-byte, 8-aligned u64 cell shared with the device.
pub(crate) struct DoorbellCell {
    pub(crate) ptr: NonNull<AtomicU64>,
    pub(crate) _keepalive: Arc<dyn Any + Send + Sync>,
}
