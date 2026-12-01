use crate::b::embedding_write::EmbeddingWrite;
use crate::b::ring_tx::RingTx;

/// Only producer of the write queue.
pub(crate) struct WriteProducer {
    pub(crate) tx: RingTx<EmbeddingWrite>,
}

#[cfg(test)]
#[path = "test/write_producer.rs"]
mod tests;
