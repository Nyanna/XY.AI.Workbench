use crate::a::doorbell_cell::DoorbellCell;
use std::sync::atomic::AtomicU64;

impl DoorbellCell {
    pub(crate) fn atomic(&self) -> &AtomicU64 {
        unsafe { self.ptr.as_ref() }
    }
}
