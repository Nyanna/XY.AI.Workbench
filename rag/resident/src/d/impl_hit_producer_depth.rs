use crate::c::hit_producer::HitProducer;
use crate::b::kernel_hit::KernelHit;
use crate::b::ring_tx::RingTx;

impl HitProducer {
    pub(crate) fn depth(&self) -> usize {
        self.tx.depth()
    }
}
