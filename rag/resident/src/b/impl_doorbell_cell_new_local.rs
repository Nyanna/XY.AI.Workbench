use crate::a::doorbell_cell::DoorbellCell;
use std::convert::From;
use std::ops::Deref;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

impl DoorbellCell {
    /// Host-only heap cell with initial value 0.
    pub(crate) fn new_local() -> DoorbellCell {
        let cell = Arc::new(AtomicU64::new(0));
        let ptr = NonNull::from(&*cell);
        DoorbellCell {
            ptr,
            _keepalive: cell,
        }
    }
}
