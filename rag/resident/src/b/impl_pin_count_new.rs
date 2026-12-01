use crate::a::pin_count::PinCount;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

impl PinCount {
    pub(crate) fn new() -> Self {
        Self(Arc::new(AtomicUsize::new(0)))
    }
}

#[cfg(test)]
#[path = "test/impl_pin_count_new.rs"]
mod tests;
