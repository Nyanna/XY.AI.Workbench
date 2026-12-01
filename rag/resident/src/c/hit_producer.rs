use crate::b::kernel_hit::KernelHit;
use crate::b::ring_tx::RingTx;

/// Only producer of the hit queue.
pub(crate) struct HitProducer {
    pub(crate) tx: RingTx<KernelHit>,
}
