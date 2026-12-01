use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::cmp::PartialOrd;
use std::mem::drop;
use std::ops::Deref;
use std::ops::DerefMut;

impl StampSignal {
    /// Sets the value to `max(old, new)` and wakes all observers.
    pub(crate) fn publish(&self, stamp: Stamp) {
        let mut guard = self.value.lock().unwrap_or_else(|e| e.into_inner());
        if stamp > *guard {
            *guard = stamp;
        }
        drop(guard);
        self.changed.notify_all();
    }
}
