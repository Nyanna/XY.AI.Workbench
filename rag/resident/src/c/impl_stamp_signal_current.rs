use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::ops::Deref;

impl StampSignal {
    pub(crate) fn current(&self) -> Stamp {
        *self.value.lock().unwrap_or_else(|e| e.into_inner())
    }
}
