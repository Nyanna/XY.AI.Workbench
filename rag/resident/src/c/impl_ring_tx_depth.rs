use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Relaxed;
use crate::a::ring::Ring;
use crate::b::ring_tx::RingTx;

impl<T> RingTx<T> {
    pub(crate) fn depth(&self) -> usize {
        let head = self.ring.head.load(Acquire);
        let tail = self.ring.tail.load(Relaxed);
        tail - head
    }
}
