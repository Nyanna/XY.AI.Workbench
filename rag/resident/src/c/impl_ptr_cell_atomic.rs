use crate::b::ptr_cell::PtrCell;
use std::sync::atomic::AtomicU64;

impl PtrCell {
    pub(crate) fn atomic(&self) -> &AtomicU64 {
        unsafe { self.ptr.as_ref() }
    }
}
