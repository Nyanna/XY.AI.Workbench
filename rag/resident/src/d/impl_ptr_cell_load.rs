use std::sync::atomic::Ordering::Acquire;
use crate::b::ptr_cell::PtrCell;

impl PtrCell {
    /// Acquire load; allowed at any time.
    pub(crate) fn load(&self) -> u64 {
        self.atomic().load(Acquire)
    }
}
