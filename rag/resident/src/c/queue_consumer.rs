use crate::b::embedding_write::EmbeddingWrite;
use crate::b::kernel_hit::KernelHit;
use crate::b::ring_rx::RingRx;

/// Only consumer of both queues.
pub(crate) struct QueueConsumer {
    pub(crate) writes: RingRx<EmbeddingWrite>,
    pub(crate) hits: RingRx<KernelHit>,
}
