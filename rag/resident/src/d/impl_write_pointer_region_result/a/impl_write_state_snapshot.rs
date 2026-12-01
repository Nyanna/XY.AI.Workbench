use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;
use std::sync::atomic::Ordering;

impl WriteState {
    pub(crate) fn snapshot(&self) -> StateSnapshot {
        StateSnapshot {
            ptr: self.ptr.load(Ordering::Acquire),
            overflow_min: self.overflow_min.load(Ordering::Acquire),
            capacity: self.capacity,
            overflow: self.overflow_flag.load(Ordering::Acquire) != 0,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_write_state_snapshot.rs"]
mod tests;
