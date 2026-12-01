use crate::c::hit_producer::HitProducer;
use crate::b::kernel_hit::KernelHit;
use crate::b::ring_tx::RingTx;

impl HitProducer {
    pub(crate) fn capacity(&self) -> usize {
        self.tx.capacity()
    }
}
