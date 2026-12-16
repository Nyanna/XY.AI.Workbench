use crate::b::ptr_cell::PtrCell;
use std::sync::atomic::Ordering;

impl PtrCell {
    /// Acquire load; allowed at any time.
    pub(crate) fn load(&self) -> u64 {
        self.atomic().load(Ordering::Acquire)
    }
}
