use crate::a::no_overflow::NO_OVERFLOW;
use crate::a::write_state::WriteState;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;

impl WriteState {
    pub(crate) fn new(capacity: u64) -> WriteState {
        WriteState {
            ptr: AtomicU64::new(0),
            overflow_min: AtomicU64::new(NO_OVERFLOW),
            capacity,
            overflow_flag: AtomicU32::new(0),
            logged: AtomicU32::new(0),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_write_state_new.rs"]
mod tests;
