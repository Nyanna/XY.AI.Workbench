use crate::a::ring::Ring;
use crate::b::ring_rx::RingRx;
use std::sync::atomic::Ordering;

impl<T> RingRx<T> {
    pub(crate) fn depth(&self) -> usize {
        let head = self.ring.head.load(Ordering::Relaxed);
        let tail = self.ring.tail.load(Ordering::Acquire);
        tail - head
    }
}
