use crate::b::embedding_write::EmbeddingWrite;
use crate::b::ring_tx::RingTx;
use crate::c::write_producer::WriteProducer;

impl WriteProducer {
    pub(crate) fn capacity(&self) -> usize {
        self.tx.capacity()
    }
}
