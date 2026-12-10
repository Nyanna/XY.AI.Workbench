use crate::a::chunk_meta::ChunkMeta;
use crate::b::embedding_write::EmbeddingWrite;
use crate::a::entry_id::EntryId;
use crate::n::index_sync::IndexSync;
use crate::h::pending_meta_index::PendingMetaIndex;
use crate::b::push_error::PushError;
use crate::a::queue_error::QueueError;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
use crate::c::write_producer::WriteProducer;
use crate::a::lock::lock;
use std::mem::drop;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

impl IndexSync {
    /// Announces committed kernel writes with the locations of their entries. A full queue is
    /// drained by a pass first.
    pub(crate) fn announce(&self, writes: Vec<(EmbeddingWrite, ChunkMeta)>) -> Result<(), String> {
        for (write, meta) in writes {
            lock(&self.metas.metas).insert(write.entry, meta);
            let mut producer = lock(&self.writes);
            let pushed = match producer.push(write) {
                Ok(()) => Ok(()),
                Err(full) => {
                    drop(producer);
                    self.pass()?;
                    lock(&self.writes).push(full.item)
                }
            };
            if let Err(full) = pushed {
                lock(&self.metas.metas).remove(&write.entry);
                return Err(format!("the write queue of the index is {:?}", full.error));
            }
            lock(&self.announced).push(write);
        }
        Ok(())
    }
}
