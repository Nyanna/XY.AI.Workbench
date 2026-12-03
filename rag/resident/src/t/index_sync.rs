use crate::b::embedding_write::EmbeddingWrite;
use crate::c::write_producer::WriteProducer;
use crate::l::communication_slot::CommunicationSlot;
use crate::m::gpu_manager::GpuManager;
use crate::t::pending_meta_index::PendingMetaIndex;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

/// Synchronization of one GPU index with its index store: kernel writes announced here are read
/// back from VRAM by the communication slot and written into the store with their locations.
pub(crate) struct IndexSync {
    pub(crate) gpu: Arc<GpuManager>,
    pub(crate) metas: Arc<PendingMetaIndex>,
    pub(crate) writes: Mutex<WriteProducer>,
    pub(crate) slot: Mutex<CommunicationSlot>,
    /// Announced writes not yet applied by a pass.
    pub(crate) announced: Mutex<Vec<EmbeddingWrite>>,
}
