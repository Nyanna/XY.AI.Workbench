use crate::a::chunk_meta::ChunkMeta;
use crate::a::entry_id::EntryId;
use crate::g::index_store::IndexStore;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use crate::d::index::Index;
/// The index store as the communication slot writes into it: an entry whose location was
/// announced is created with that location, every other call goes to the store unchanged.
pub(crate) struct PendingMetaIndex {
    pub(crate) store: Arc<dyn Index>,
    pub(crate) metas: Mutex<HashMap<EntryId, ChunkMeta>>,
}
