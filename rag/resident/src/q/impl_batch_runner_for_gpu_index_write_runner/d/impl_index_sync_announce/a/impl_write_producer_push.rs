use crate::b::embedding_write::EmbeddingWrite;
use crate::a::log_target_hit::LOG_TARGETHit;
use crate::b::push_error::PushError;
use crate::a::queue_error::QueueError;
use crate::b::ring_tx::RingTx;
use crate::c::write_producer::WriteProducer;
use log::debug;
use log::warn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::queue_error::QueueError::Full;

impl WriteProducer {
    pub(crate) fn push(&mut self, w: EmbeddingWrite) -> Result<(), PushError<EmbeddingWrite>> {
        match self.tx.push(w) {
            Ok(()) => {
                debug!(
                    target : LOG_TARGETHit, "push queue=write depth={}", self.tx.depth()
                );
                Ok(())
            }
            Err(item) => {
                warn!(
                    target : LOG_TARGETHit, "queue full queue=write capacity={}", self.tx
                    .capacity()
                );
                Err(PushError {
                    item,
                    error: Full,
                })
            }
        }
    }
}
