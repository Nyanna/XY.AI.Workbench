use crate::b::embedding_write::EmbeddingWrite;
use crate::c::queue_consumer::QueueConsumer;
use crate::b::ring_rx::RingRx;

impl QueueConsumer {
    pub(crate) fn write_depth(&self) -> usize {
        self.writes.depth()
    }
}

#[cfg(test)]
#[path = "test/impl_queue_consumer_write_depth.rs"]
mod tests;
