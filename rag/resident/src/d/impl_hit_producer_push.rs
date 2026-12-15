use crate::c::hit_producer::HitProducer;
use crate::b::kernel_hit::KernelHit;
use crate::a::log_target_hit::LOG_TARGETHit;
use crate::b::push_error::PushError;
use crate::a::queue_error::QueueError;
use crate::b::ring_tx::RingTx;
use log::debug;
use log::warn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::queue_error::QueueError::Full;

impl HitProducer {
    pub(crate) fn push(&mut self, h: KernelHit) -> Result<(), PushError<KernelHit>> {
        match self.tx.push(h) {
            Ok(()) => {
                debug!(target : LOG_TARGETHit, "push queue=hit depth={}", self.tx.depth());
                Ok(())
            }
            Err(item) => {
                warn!(
                    target : LOG_TARGETHit, "queue full queue=hit capacity={}", self.tx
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
