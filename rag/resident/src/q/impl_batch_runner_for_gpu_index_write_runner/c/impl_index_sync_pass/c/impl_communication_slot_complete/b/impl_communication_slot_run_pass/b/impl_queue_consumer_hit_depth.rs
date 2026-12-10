use crate::b::kernel_hit::KernelHit;
use crate::c::queue_consumer::QueueConsumer;
use crate::b::ring_rx::RingRx;

impl QueueConsumer {
    pub(crate) fn hit_depth(&self) -> usize {
        self.hits.depth()
    }
}
