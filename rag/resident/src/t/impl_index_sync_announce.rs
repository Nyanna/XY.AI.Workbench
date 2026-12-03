use crate::a::lock::lock;
use crate::b::embedding_write::EmbeddingWrite;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::index_sync::IndexSync;
use std::iter::IntoIterator;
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
