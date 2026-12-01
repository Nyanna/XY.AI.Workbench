use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;

/// Shared host/device state; the device source declares the identical layout.
#[repr(C)]
pub(crate) struct WriteState {
    pub(crate) ptr: AtomicU64,
    pub(crate) overflow_min: AtomicU64,
    pub(crate) capacity: u64,
    pub(crate) overflow_flag: AtomicU32,
    pub(crate) logged: AtomicU32,
}

#[cfg(test)]
#[path = "test/write_state.rs"]
mod tests;
