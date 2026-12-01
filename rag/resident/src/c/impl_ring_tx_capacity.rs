use crate::a::ring::Ring;
use crate::b::ring_tx::RingTx;

impl<T> RingTx<T> {
    pub(crate) fn capacity(&self) -> usize {
        self.ring.buf.len()
    }
}
