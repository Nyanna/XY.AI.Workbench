use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use std::clone::Clone;
use std::sync::Arc;

impl StampSignal {
    pub(crate) fn observer(self: &Arc<Self>) -> StampObserver {
        StampObserver {
            signal: Arc::clone(self),
            seen: self.current(),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_stamp_signal_observer.rs"]
mod tests;
