use crate::a::pin_count::PinCount;
use std::sync::atomic::Ordering;

impl PinCount {
    pub(crate) fn count(&self) -> usize {
        self.0.load(Ordering::Acquire)
    }
}
