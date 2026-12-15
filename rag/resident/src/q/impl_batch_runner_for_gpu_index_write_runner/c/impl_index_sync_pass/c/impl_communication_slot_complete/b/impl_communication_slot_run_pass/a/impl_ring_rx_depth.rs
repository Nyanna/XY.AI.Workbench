use crate::a::ring::Ring;
use crate::b::ring_rx::RingRx;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Relaxed;

impl<T> RingRx<T> {
    pub(crate) fn depth(&self) -> usize {
        let head = self.ring.head.load(Relaxed);
        let tail = self.ring.tail.load(Acquire);
        tail - head
    }
}
