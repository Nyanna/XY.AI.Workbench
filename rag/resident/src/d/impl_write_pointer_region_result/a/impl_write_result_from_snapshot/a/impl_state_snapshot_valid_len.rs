use crate::a::state_snapshot::StateSnapshot;
use std::cmp::Ord;

impl StateSnapshot {
    /// `min(overflow_min, ptr, capacity)`
    pub(crate) fn valid_len(&self) -> u64 {
        self.overflow_min.min(self.ptr).min(self.capacity)
    }
}

#[cfg(test)]
#[path = "test/impl_state_snapshot_valid_len.rs"]
mod tests;
