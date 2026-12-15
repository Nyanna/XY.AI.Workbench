use crate::a::pin_count::PinCount;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Acquire;

impl PinCount {
    pub(crate) fn count(&self) -> usize {
        self.0.load(Acquire)
    }
}
