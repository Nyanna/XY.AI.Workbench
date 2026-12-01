use crate::a::ring::Ring;
use crate::b::ring_tx::RingTx;
use std::sync::atomic::Ordering;

impl<T> RingTx<T> {
    pub(crate) fn depth(&self) -> usize {
        let head = self.ring.head.load(Ordering::Acquire);
        let tail = self.ring.tail.load(Ordering::Relaxed);
        tail - head
    }
}
