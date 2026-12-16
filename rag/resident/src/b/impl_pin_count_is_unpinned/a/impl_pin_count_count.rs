use std::sync::atomic::Ordering::Acquire;
use crate::a::pin_count::PinCount;

impl PinCount {
    pub(crate) fn count(&self) -> usize {
        self.0.load(Acquire)
    }
}
