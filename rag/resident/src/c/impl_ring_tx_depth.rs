use crate::a::ring::Ring;
use crate::b::ring_tx::RingTx;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Relaxed;

impl<T> RingTx<T> {
    pub(crate) fn depth(&self) -> usize {
        let head = self.ring.head.load(Acquire);
        let tail = self.ring.tail.load(Relaxed);
        tail - head
    }
}
